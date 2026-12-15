use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

const MAX_BYTES: u64 = 512 * 1024 * 1024;

pub fn safe_relative(name: &str) -> Result<PathBuf, String> {
    let name = name.replace('\\', "/");
    if name.is_empty() || name.starts_with('/') || name.contains('\0') {
        return Err("O pacote tem um caminho inválido.".into());
    }
    let mut relative = PathBuf::new();
    for part in name.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." || part.contains(':') || part.contains('\0') {
            return Err("O pacote tem um caminho inválido.".into());
        }
        relative.push(part);
    }
    if relative.as_os_str().is_empty() {
        return Err("O pacote tem um caminho inválido.".into());
    }
    if relative.components().any(|component| !matches!(component, Component::Normal(_))) {
        return Err("O pacote tem um caminho inválido.".into());
    }
    Ok(relative)
}

pub fn extract_zip(archive_path: &Path, dest: &Path) -> Result<(), String> {
    let file = File::open(archive_path).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
    let mut written = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
        if entry.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000) {
            return Err("O pacote tem um caminho inválido.".into());
        }
        let relative = safe_relative(entry.name())?;
        if entry.enclosed_name().is_none() {
            return Err("O pacote tem um caminho inválido.".into());
        }
        let declared = entry.size();
        let target = dest.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
            continue;
        }
        written = write_reader(&target, &mut entry, declared, written)?;
    }
    Ok(())
}

pub fn extract_7z(archive_path: &Path, dest: &Path) -> Result<(), String> {
    let mut written = 0u64;
    sevenz_rust2::decompress_file_with_extract_fn(archive_path, dest, |entry, reader, root| {
        if entry.is_anti_item {
            return Err(invalid_path());
        }
        let relative = safe_relative(entry.name()).map_err(|_| invalid_path())?;
        let target = root.join(relative);
        if entry.is_directory && !entry.has_stream {
            fs::create_dir_all(&target).map_err(sevenz_io)?;
            return Ok(true);
        }
        written = write_reader(&target, reader, entry.size, written).map_err(|message| sevenz_io(io::Error::other(message)))?;
        Ok(true)
    })
    .map_err(|_| "Não foi possível extrair o pacote.".to_string())
}

fn invalid_path() -> sevenz_rust2::Error {
    sevenz_io(io::Error::new(io::ErrorKind::InvalidInput, "caminho inválido"))
}

fn sevenz_io(error: io::Error) -> sevenz_rust2::Error {
    sevenz_rust2::Error::Io(error, std::borrow::Cow::Borrowed("extração"))
}

fn write_reader(target: &Path, reader: &mut dyn Read, declared: u64, written: u64) -> Result<u64, String> {
    if declared > MAX_BYTES || written.saturating_add(declared) > MAX_BYTES {
        return Err("O pacote é grande demais.".into());
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
    }
    let mut file = File::create(target).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
    let mut limited = reader.take(MAX_BYTES - written + 1);
    let copied = io::copy(&mut limited, &mut file).map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
    file.flush().map_err(|_| "Não foi possível extrair o pacote.".to_string())?;
    let total = written.saturating_add(copied);
    if total > MAX_BYTES {
        return Err("O pacote é grande demais.".into());
    }
    Ok(total)
}

pub fn find_exe(root: &Path, file_name: &str) -> Result<PathBuf, String> {
    let mut stack = vec![root.to_path_buf()];
    let mut found: Option<(usize, PathBuf)> = None;
    while let Some(dir) = stack.pop() {
        let entries = fs::read_dir(&dir).map_err(|_| "Não foi possível ler o pacote.".to_string())?;
        for entry in entries {
            let entry = entry.map_err(|_| "Não foi possível ler o pacote.".to_string())?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|_| "Não foi possível ler o pacote.".to_string())?;
            if kind.is_symlink() {
                return Err("O pacote tem um caminho inválido.".into());
            }
            if kind.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path.file_name().and_then(|value| value.to_str()).unwrap_or("");
            if !name.eq_ignore_ascii_case(file_name) {
                continue;
            }
            let depth = path.components().count();
            if found.as_ref().is_none_or(|(current, _)| depth < *current) {
                found = Some((depth, path));
            }
        }
    }
    found.map(|(_, path)| path).ok_or_else(|| "O executável não veio no pacote.".to_string())
}

#[cfg(test)]
mod tests {
    use super::{extract_zip, safe_relative};
    use std::io::{Cursor, Write};
    use std::path::Path;

    #[test]
    fn rejects_paths_that_leave_the_folder() {
        assert!(safe_relative("../x.exe").is_err());
        assert!(safe_relative("a/../../x.exe").is_err());
        assert!(safe_relative("/etc/passwd").is_err());
        assert!(safe_relative("C:/Windows/x.exe").is_err());
        assert!(safe_relative(r"..\x.exe").is_err());
        assert_eq!(
            safe_relative("pasta/duckstation-qt-x64-ReleaseLTCG.exe").unwrap(),
            Path::new("pasta").join("duckstation-qt-x64-ReleaseLTCG.exe")
        );
    }

    #[test]
    fn zip_extract_refuses_a_parent_entry() {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            writer.start_file("../escape.txt", zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(b"no").unwrap();
            writer.finish().unwrap();
        }
        let root = std::env::temp_dir().join(format!("launcher-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let archive_path = root.join("bad.zip");
        std::fs::write(&archive_path, cursor.get_ref()).unwrap();
        let dest = root.join("out");
        std::fs::create_dir_all(&dest).unwrap();
        assert!(extract_zip(&archive_path, &dest).is_err());
        assert!(!root.join("escape.txt").exists());
        assert!(!dest.join("escape.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
