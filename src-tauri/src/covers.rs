use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

const HOST: &str = "thumbnails.libretro.com";
const MAX_COVER_BYTES: u64 = 4 * 1024 * 1024;
const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];

const FORBIDDEN: &[char] = &['&', '*', '/', ':', '`', '<', '>', '?', '\\', '|', '"'];

pub struct DownloadedCover(PathBuf);

impl Drop for DownloadedCover {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.0);
        }
    }
}

impl DownloadedCover {
    pub fn path(&self) -> &Path {
        &self.0
    }
}

pub fn playlists(profile_id: &str) -> Option<&'static [&'static str]> {
    Some(match profile_id {
        "duckstation" => &["Sony - PlayStation"],
        "pcsx2" => &["Sony - PlayStation 2"],
        "snes9x" => &["Nintendo - Super Nintendo Entertainment System"],
        "dolphin" => &["Nintendo - GameCube", "Nintendo - Wii"],
        "mesen" => &[
            "Nintendo - Nintendo Entertainment System",
            "Nintendo - Super Nintendo Entertainment System",
        ],
        "ppsspp" => &["Sony - PlayStation Portable"],
        "mgba" => &["Nintendo - Game Boy Advance"],
        "melonds" => &["Nintendo - Nintendo DS"],
        "flycast" => &["Sega - Dreamcast"],
        "rpcs3" => &["Sony - PlayStation 3"],
        "azahar" => &["Nintendo - Nintendo 3DS"],
        "xemu" => &["Microsoft - Xbox"],
        "xenia" => &["Microsoft - Xbox 360"],
        "ryujinx" => &["Nintendo - Nintendo Switch"],
        _ => return None,
    })
}

pub fn scrub(name: &str) -> String {
    name.chars()
        .map(|ch| if FORBIDDEN.contains(&ch) { '_' } else { ch })
        .collect()
}

pub fn candidate_names(rom_path: Option<&str>, title: &str) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(rom_path) = rom_path {
        if let Some(stem) = Path::new(rom_path).file_stem().and_then(|value| value.to_str()) {
            push_name(&mut names, stem);
        }
    }
    push_name(&mut names, title);
    names
}

fn push_name(names: &mut Vec<String>, raw: &str) {
    let name = scrub(raw.trim());
    if name.is_empty() || names.iter().any(|item| item == &name) {
        return;
    }
    names.push(name);
}

pub fn thumbnail_url(system: &str, name: &str) -> reqwest::Url {
    let mut url = reqwest::Url::parse("https://thumbnails.libretro.com/").expect("host das capas");
    url.path_segments_mut()
        .expect("host das capas")
        .push(system)
        .push("Named_Boxarts")
        .push(&format!("{name}.png"));
    url
}

pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("launcher")
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let host = attempt.url().host_str().unwrap_or("");
            let https = attempt.url().scheme() == "https";
            if attempt.previous().len() > 5 || !https || host != HOST {
                attempt.error(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "host"))
            } else {
                attempt.follow()
            }
        }))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|_| "Não foi possível baixar as capas.".to_string())
}

pub async fn pull(
    client: &reqwest::Client,
    profile_id: &str,
    rom_path: Option<&str>,
    title: &str,
) -> Result<Option<DownloadedCover>, String> {
    let systems = playlists(profile_id).ok_or("Este emulador não tem capas no Libretro.")?;
    let names = candidate_names(rom_path, title);
    if names.is_empty() {
        return Ok(None);
    }
    for name in &names {
        for system in systems {
            let url = thumbnail_url(system, name);
            let dest = std::env::temp_dir().join(format!("launcher-cover-{}.png", uuid::Uuid::new_v4()));
            match download_png(client, &url, &dest).await {
                Ok(true) => return Ok(Some(DownloadedCover(dest))),
                Ok(false) => {
                    let _ = fs::remove_file(&dest);
                }
                Err(error) => {
                    let _ = fs::remove_file(&dest);
                    return Err(error);
                }
            }
        }
    }
    Ok(None)
}

async fn download_png(client: &reqwest::Client, url: &reqwest::Url, dest: &Path) -> Result<bool, String> {
    if url.scheme() != "https" || url.host_str() != Some(HOST) {
        return Err("Não foi possível baixar as capas.".into());
    }
    let mut response = client
        .get(url.clone())
        .send()
        .await
        .map_err(|_| "Não foi possível baixar as capas.".to_string())?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(false);
    }
    if !response.status().is_success() {
        return Err("Não foi possível baixar as capas.".into());
    }
    if response
        .content_length()
        .is_some_and(|size| size > MAX_COVER_BYTES || size < PNG_MAGIC.len() as u64)
    {
        return Ok(false);
    }
    let mut file = File::create(dest).map_err(|_| "Não foi possível baixar as capas.".to_string())?;
    let mut received = 0u64;
    let mut header = [0u8; 8];
    let mut header_len = 0usize;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Não foi possível baixar as capas.".to_string())?
    {
        received += chunk.len() as u64;
        if received > MAX_COVER_BYTES {
            return Ok(false);
        }
        if header_len < PNG_MAGIC.len() {
            let take = (PNG_MAGIC.len() - header_len).min(chunk.len());
            header[header_len..header_len + take].copy_from_slice(&chunk[..take]);
            header_len += take;
            if header_len == PNG_MAGIC.len() && header != PNG_MAGIC {
                return Ok(false);
            }
        }
        file.write_all(&chunk)
            .map_err(|_| "Não foi possível baixar as capas.".to_string())?;
    }
    file.flush()
        .map_err(|_| "Não foi possível baixar as capas.".to_string())?;
    Ok(header_len == PNG_MAGIC.len() && header == PNG_MAGIC)
}

#[cfg(test)]
mod tests {
    use super::{candidate_names, playlists, scrub, thumbnail_url};

    #[test]
    fn ampersand_in_the_name_becomes_underscore() {
        assert_eq!(
            scrub("Adventures of Batman & Robin, The (USA)"),
            "Adventures of Batman _ Robin, The (USA)"
        );
    }

    #[test]
    fn forbidden_characters_become_underscore() {
        assert_eq!(scrub(r#"A&B*C/D:E`F<G>H?I\J|K"L"#), "A_B_C_D_E_F_G_H_I_J_K_L");
    }

    #[test]
    fn thumbnail_url_points_at_named_boxart() {
        let url = thumbnail_url("Sony - PlayStation", "Crash Bandicoot (USA)");
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("thumbnails.libretro.com"));
        assert_eq!(
            url.path(),
            "/Sony%20-%20PlayStation/Named_Boxarts/Crash%20Bandicoot%20(USA).png"
        );
    }

    #[test]
    fn catalog_profiles_map_to_one_playlist() {
        assert_eq!(playlists("duckstation"), Some(&["Sony - PlayStation"][..]));
        assert_eq!(playlists("pcsx2"), Some(&["Sony - PlayStation 2"][..]));
        assert_eq!(
            playlists("snes9x"),
            Some(&["Nintendo - Super Nintendo Entertainment System"][..])
        );
    }

    #[test]
    fn dolphin_tries_gamecube_before_wii() {
        assert_eq!(
            playlists("dolphin"),
            Some(&["Nintendo - GameCube", "Nintendo - Wii"][..])
        );
    }

    #[test]
    fn mesen_tries_nes_before_snes() {
        assert_eq!(
            playlists("mesen"),
            Some(
                &[
                    "Nintendo - Nintendo Entertainment System",
                    "Nintendo - Super Nintendo Entertainment System",
                ][..]
            )
        );
    }

    #[test]
    fn retroarch_and_unknown_profiles_have_no_covers() {
        assert!(playlists("retroarch").is_none());
        assert!(playlists("").is_none());
    }

    #[test]
    fn rom_name_comes_before_a_different_title() {
        let names = candidate_names(Some("Super Mario World (USA).sfc"), "SMW");
        assert_eq!(
            names,
            vec!["Super Mario World (USA)".to_string(), "SMW".to_string()]
        );
    }

    #[test]
    fn matching_title_is_not_repeated() {
        let names = candidate_names(
            Some("Super Mario World (USA).sfc"),
            "Super Mario World (USA)",
        );
        assert_eq!(names, vec!["Super Mario World (USA)".to_string()]);
    }

    #[test]
    fn rom_ampersand_is_scrubbed() {
        let names = candidate_names(Some("Batman & Robin.sfc"), "Batman & Robin");
        assert_eq!(names, vec!["Batman _ Robin".to_string()]);
    }
}
