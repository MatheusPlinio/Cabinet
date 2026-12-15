use std::fs::{self, File};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

use crate::archive;
use crate::catalog::{self, RemoteAsset};

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallProgress {
    profile_id: String,
    phase: String,
    received: u64,
    total: Option<u64>,
}

struct TempFile(PathBuf);

impl Drop for TempFile {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.0);
        }
    }
}

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() && self.0.exists() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

pub fn managed_root(data_dir: &Path, profile_id: &str) -> PathBuf {
    data_dir.join("emulators").join(profile_id)
}

pub fn exe_is_managed(data_dir: &Path, profile_id: &str, exe: &Path) -> bool {
    if catalog::find(profile_id).is_none() {
        return false;
    }
    lexical(exe).starts_with(&lexical(&managed_root(data_dir, profile_id)))
}

pub fn remove_managed(data_dir: &Path, profile_id: &str, exe: &Path) -> Result<(), String> {
    if !exe_is_managed(data_dir, profile_id, exe) {
        return Ok(());
    }
    let root = managed_root(data_dir, profile_id);
    if root.exists() {
        fs::remove_dir_all(root).map_err(|_| "Não foi possível apagar a pasta do emulador.".to_string())?;
    }
    Ok(())
}

pub async fn fetch(app: &AppHandle, data_dir: &Path, profile_id: &str) -> Result<PathBuf, String> {
    let spec = catalog::find(profile_id).ok_or("Emulador desconhecido.")?;
    let client = http_client()?;
    let asset = release_asset(&client, spec).await?;
    let expected = catalog::expected_sha256(spec.id, &asset.name, asset.digest.as_deref())?;
    let url = reqwest::Url::parse(&asset.url).map_err(|_| "Não foi possível baixar o emulador.".to_string())?;
    if url.scheme() != "https" || !allowed_host(url.host_str().unwrap_or("")) {
        return Err("Não foi possível baixar o emulador.".into());
    }

    let temp = TempFile(std::env::temp_dir().join(format!("launcher-{}-{}", spec.id, uuid::Uuid::new_v4())));
    {
        let mut response = client.get(url).send().await.map_err(|_| "Não foi possível baixar o emulador.".to_string())?;
        if !response.status().is_success() {
            return Err("Não foi possível baixar o emulador.".into());
        }
        let total = response.content_length();
        let mut file = File::create(&temp.0).map_err(|_| "Não foi possível baixar o emulador.".to_string())?;
        let mut hasher = Sha256::new();
        let mut received = 0u64;
        let mut marked = 0u64;
        progress(app, spec.id, "download", 0, total);
        while let Some(chunk) = response.chunk().await.map_err(|_| "Não foi possível baixar o emulador.".to_string())? {
            hasher.update(&chunk);
            file.write_all(&chunk).map_err(|_| "Não foi possível baixar o emulador.".to_string())?;
            received += chunk.len() as u64;
            if received - marked >= 256 * 1024 || total.is_some_and(|size| received >= size) {
                marked = received;
                progress(app, spec.id, "download", received, total);
            }
        }
        file.flush().map_err(|_| "Não foi possível baixar o emulador.".to_string())?;
        let actual = hex_encode(&hasher.finalize());
        if actual != expected {
            return Err("O arquivo baixado não confere.".into());
        }
    }

    let root = data_dir.join("emulators");
    fs::create_dir_all(&root).map_err(|_| "Não foi possível preparar a pasta do emulador.".to_string())?;
    let dest = managed_root(data_dir, spec.id);
    let staging = root.join(format!(".{}-staging", spec.id));
    if staging.exists() {
        fs::remove_dir_all(&staging).map_err(|_| "Não foi possível preparar a pasta do emulador.".to_string())?;
    }
    fs::create_dir_all(&staging).map_err(|_| "Não foi possível preparar a pasta do emulador.".to_string())?;
    let _staging = TempDir(staging.clone());
    progress(app, spec.id, "extract", 0, None);
    if asset.name.ends_with(".zip") {
        archive::extract_zip(&temp.0, &staging)?;
    } else if asset.name.ends_with(".7z") {
        archive::extract_7z(&temp.0, &staging)?;
    } else {
        return Err("O release oficial não tem o pacote para Windows.".into());
    }
    let found = archive::find_exe(&staging, spec.exe_name)?;
    if let Some(marker) = spec.marker {
        let marker_path = found
            .parent()
            .ok_or("O executável não veio no pacote.")?
            .join(marker);
        if !marker_path.exists() {
            fs::write(&marker_path, "").map_err(|_| "Não foi possível preparar o emulador.".to_string())?;
        }
    }
    let relative = found
        .strip_prefix(&staging)
        .map_err(|_| "O executável não veio no pacote.".to_string())?
        .to_path_buf();
    replace_dir(&staging, &dest)?;
    let exe = dest.join(relative);
    if !exe.is_file() {
        return Err("O executável não veio no pacote.".into());
    }
    Ok(exe)
}

pub fn parent_dir(exe: &Path) -> Result<String, String> {
    exe.parent()
        .filter(|path| path.is_dir())
        .map(|path| path.to_string_lossy().into_owned())
        .ok_or_else(|| "O emulador não foi encontrado.".to_string())
}

fn replace_dir(staging: &Path, dest: &Path) -> Result<(), String> {
    let file_name = dest.file_name().and_then(|name| name.to_str()).unwrap_or("emu");
    let backup = dest.with_file_name(format!(".{file_name}-old"));
    if backup.exists() {
        fs::remove_dir_all(&backup).map_err(|_| "Não foi possível preparar a pasta do emulador.".to_string())?;
    }
    if dest.exists() {
        fs::rename(dest, &backup).map_err(|_| {
            "Não foi possível substituir a instalação. Feche o emulador e tente de novo.".to_string()
        })?;
    }
    if fs::rename(staging, dest).is_err() {
        if backup.exists() {
            let _ = fs::rename(&backup, dest);
        }
        return Err("Não foi possível concluir a instalação.".into());
    }
    if backup.exists() {
        let _ = fs::remove_dir_all(backup);
    }
    Ok(())
}

async fn release_asset(client: &reqwest::Client, spec: &catalog::Spec) -> Result<RemoteAsset, String> {
    let url = format!("https://api.github.com/repos/{}/{}/releases/latest", spec.owner, spec.repo);
    let release: ReleaseFile = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "Não foi possível consultar o release oficial.".to_string())?
        .error_for_status()
        .map_err(|_| "Não foi possível consultar o release oficial.".to_string())?
        .json()
        .await
        .map_err(|_| "Não foi possível consultar o release oficial.".to_string())?;
    let assets: Vec<RemoteAsset> = release
        .assets
        .into_iter()
        .map(|asset| RemoteAsset {
            name: asset.name,
            url: asset.browser_download_url,
            digest: asset.digest,
        })
        .collect();
    catalog::choose_asset(spec.id, &assets).map(|asset| RemoteAsset {
        name: asset.name.clone(),
        url: asset.url.clone(),
        digest: asset.digest.clone(),
    })
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("launcher")
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let host = attempt.url().host_str().unwrap_or("");
            if attempt.previous().len() > 5 || !allowed_host(host) {
                attempt.error(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "host"))
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|_| "Não foi possível baixar o emulador.".to_string())
}

fn allowed_host(host: &str) -> bool {
    matches!(
        host,
        "api.github.com"
            | "github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
            | "github-releases.githubusercontent.com"
    )
}

fn progress(app: &AppHandle, profile_id: &str, phase: &str, received: u64, total: Option<u64>) {
    let _ = app.emit(
        "emulator-install",
        InstallProgress {
            profile_id: profile_id.to_string(),
            phase: phase.to_string(),
            received,
            total,
        },
    );
}

fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0xf) as usize] as char);
    }
    out
}

#[derive(serde::Deserialize)]
struct ReleaseFile {
    assets: Vec<AssetFile>,
}

#[derive(serde::Deserialize)]
struct AssetFile {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}
