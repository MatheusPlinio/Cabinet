use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::catalog;
use crate::iniutil::{self, Update};
use crate::models::EmulatorOptions;

pub fn apply(profile_id: &str, exe: &Path, options: &EmulatorOptions) -> Result<(), String> {
    let Some(path) = config_path(profile_id, exe) else {
        return Ok(());
    };
    let mut updates = catalog::patches(profile_id, options);
    if profile_id == "duckstation" {
        let bios = bios_dir(exe)?;
        fs::create_dir_all(&bios).map_err(|_| "Não foi possível gravar as opções.".to_string())?;
        updates.push(Update {
            section: "BIOS".into(),
            key: "SearchDirectory".into(),
            value: bios.to_string_lossy().into_owned(),
        });
    }
    if profile_id == "pcsx2" {
        fs::create_dir_all(bios_dir(exe)?).map_err(|_| "Não foi possível gravar as opções.".to_string())?;
    }
    let original = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(_) => return Err("Não foi possível ler a configuração do emulador.".into()),
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| "Não foi possível gravar as opções.".to_string())?;
    }
    let merged = iniutil::merge(&original, &updates);
    fs::write(path, merged).map_err(|_| "Não foi possível gravar as opções.".to_string())
}

pub fn place_bios(exe: &Path, source: Option<&str>) -> Result<Option<String>, String> {
    let Some(source) = source.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let source_path = PathBuf::from(source);
    let meta = fs::metadata(&source_path).map_err(|_| "A BIOS não foi encontrada.".to_string())?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > 16 * 1024 * 1024 {
        return Err("Escolha o arquivo de BIOS que já está neste computador.".into());
    }
    let name = file_name(&source_path)?;
    let dest_dir = bios_dir(exe)?;
    fs::create_dir_all(&dest_dir).map_err(|_| "Não foi possível copiar a BIOS.".to_string())?;
    let dest = dest_dir.join(name);
    if same_file(&source_path, &dest) {
        return Ok(Some(dest.to_string_lossy().into_owned()));
    }
    fs::copy(&source_path, &dest).map_err(|_| "Não foi possível copiar a BIOS.".to_string())?;
    Ok(Some(dest.to_string_lossy().into_owned()))
}

fn config_path(profile_id: &str, exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    match profile_id {
        "duckstation" => Some(dir.join("settings.ini")),
        "pcsx2" => Some(dir.join("inis").join("PCSX2.ini")),
        "snes9x" => Some(dir.join("snes9x.conf")),
        _ => None,
    }
}

fn bios_dir(exe: &Path) -> Result<PathBuf, String> {
    exe.parent()
        .map(|dir| dir.join("bios"))
        .ok_or_else(|| "O emulador não foi encontrado.".to_string())
}

fn file_name(path: &Path) -> Result<String, String> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or("A BIOS não foi encontrada.")?;
    if name.is_empty() || name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        return Err("A BIOS não foi encontrada.".into());
    }
    Ok(name.to_string())
}

fn same_file(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::apply;
    use crate::models::EmulatorOptions;
    use std::fs;

    #[test]
    fn merges_duckstation_settings_without_dropping_unknown_keys() {
        let dir = std::env::temp_dir().join(format!("launcher-duck-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("duckstation-qt-x64-ReleaseLTCG.exe");
        fs::write(&exe, b"").unwrap();
        fs::write(dir.join("settings.ini"), "[GPU]\nRenderer = OpenGL\nTrueColor = true\n").unwrap();
        let mut options = EmulatorOptions::default();
        options.renderer = Some("Vulkan".into());
        options.vsync = false;
        options.volume = Some(40);
        apply("duckstation", &exe, &options).unwrap();
        let text = fs::read_to_string(dir.join("settings.ini")).unwrap();
        assert!(text.contains("Renderer = Vulkan"));
        assert!(text.contains("TrueColor = true"));
        assert!(text.contains("VSync = false"));
        assert!(text.contains("OutputVolume = 40"));
        assert!(text.contains("SearchDirectory = "));
        let _ = fs::remove_dir_all(&dir);
    }
}
