use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const ROM_EXTENSIONS: &[&str] = &[
    "iso", "bin", "cue", "chd", "zip", "7z", "rvz", "wbfs", "gcm", "nsp", "xci", "cia", "3ds", "cci",
    "gba", "gbc", "gb", "nds", "sfc", "smc", "nes", "n64", "z64", "v64", "md", "gen", "sms", "pce",
    "cdi", "gdi", "wad", "wux", "cso", "xex", "zar",
];

pub struct FoundRom {
    pub path: String,
    pub title: String,
}

pub struct Scan {
    pub found: Vec<FoundRom>,
    pub skipped: u32,
}

pub fn extensions_for(profile_id: &str) -> &'static [&'static str] {
    match profile_id {
        "pcsx2" => &["iso", "chd", "cso", "cue", "bin", "gz", "mdf", "nrg"],
        "duckstation" => &["cue", "bin", "chd", "pbp", "iso", "img", "m3u", "ecm"],
        "dolphin" => &[
            "iso", "gcm", "ciso", "gcz", "wbfs", "rvz", "wia", "wad", "dol", "elf", "tgc",
        ],
        "ppsspp" => &["iso", "cso", "pbp", "chd"],
        "melonds" => &["nds", "dsi"],
        "mgba" => &["gba", "gb", "gbc"],
        "flycast" => &["cdi", "gdi", "chd", "cue"],
        "azahar" => &["3ds", "cci", "cia"],
        "mesen" => &["nes", "fds", "unf", "unif", "sfc", "smc", "fig"],
        "snes9x" => &["sfc", "smc", "swc", "fig"],
        "xemu" => &["iso"],
        "xenia" => &["iso", "zar"],
        "ryujinx" => &["nsp", "xci"],
        "rpcs3" => &["iso"],
        _ => ROM_EXTENSIONS,
    }
}

pub fn path_key(path: &Path) -> String {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = resolved.to_string_lossy();
    let bare = text.strip_prefix(r"\\?\").unwrap_or(text.as_ref());
    bare.replace('/', "\\").to_ascii_lowercase()
}

pub fn collect(folder: &Path, profile_id: &str, already: &HashSet<String>) -> Result<Scan, String> {
    if !folder.is_dir() {
        return Err("A pasta não foi encontrada.".into());
    }
    let extensions = extensions_for(profile_id);
    let mut files = Vec::new();
    let mut seen_dirs = HashSet::new();
    walk(folder, true, extensions, &mut seen_dirs, &mut files)?;
    let drop_keys = referenced_keys(&files);
    let mut found = Vec::new();
    let mut skipped = 0u32;
    let mut seen_files = HashSet::new();
    for file in files {
        let key = path_key(&file);
        if drop_keys.contains(&key) || !seen_files.insert(key.clone()) {
            continue;
        }
        if already.contains(&key) {
            skipped = skipped.saturating_add(1);
            continue;
        }
        found.push(FoundRom {
            title: game_title(&file),
            path: file.to_string_lossy().into_owned(),
        });
    }
    found.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then_with(|| left.path.cmp(&right.path))
    });
    Ok(Scan { found, skipped })
}

pub fn clean_title(stem: &str) -> String {
    let spaced = stem.replace('_', " ");
    let mut out = String::new();
    let mut chars = spaced.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '[' {
            let _ = take_group(&mut chars, '[', ']');
            continue;
        }
        if ch == '(' {
            let inner = take_group(&mut chars, '(', ')');
            if keep_group(&inner) {
                push_space(&mut out);
                out.push('(');
                out.push_str(inner.trim());
                out.push(')');
            }
            continue;
        }
        out.push(ch);
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn game_title(path: &Path) -> String {
    let stem = path.file_stem().and_then(|value| value.to_str()).unwrap_or("").trim();
    let cleaned = clean_title(stem);
    if !cleaned.is_empty() {
        return cleaned;
    }
    if !stem.is_empty() {
        return stem.to_string();
    }
    "Jogo".to_string()
}

fn keep_group(inner: &str) -> bool {
    let lower = inner.to_lowercase();
    if lower.contains("disc") || lower.contains("side") {
        return true;
    }
    let compact: String = lower.chars().filter(|ch| !ch.is_whitespace() && *ch != '-').collect();
    let Some(rest) = compact.strip_prefix("cd") else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit())
}

fn push_space(out: &mut String) {
    if out.chars().next_back().is_some_and(|ch| !ch.is_whitespace()) {
        out.push(' ');
    }
}

fn take_group(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    open: char,
    close: char,
) -> String {
    let mut depth = 1;
    let mut inner = String::new();
    for ch in chars.by_ref() {
        if ch == open {
            depth += 1;
            inner.push(ch);
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                break;
            }
            inner.push(ch);
        } else {
            inner.push(ch);
        }
    }
    inner
}

fn walk(
    dir: &Path,
    strict: bool,
    extensions: &[&str],
    seen_dirs: &mut HashSet<String>,
    files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if !seen_dirs.insert(path_key(dir)) {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) if !strict => return Ok(()),
        Err(_) => return Err("Não foi possível ler a pasta.".into()),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || is_hidden(&path) {
            continue;
        }
        if path.is_dir() {
            if name.eq_ignore_ascii_case("bios") || is_reparse(&path) {
                continue;
            }
            walk(&path, false, extensions, seen_dirs, files)?;
            continue;
        }
        if path.is_file() && extension_matches(&path, extensions) {
            files.push(path);
        }
    }
    Ok(())
}

fn referenced_keys(files: &[PathBuf]) -> HashSet<String> {
    let mut keys = HashSet::new();
    for file in files {
        let Some(ext) = extension(file) else {
            continue;
        };
        let Some(text) = read_text(file) else {
            continue;
        };
        let base = file.parent().unwrap_or(file);
        let refs = match ext.as_str() {
            "cue" => cue_files(&text, base),
            "gdi" => gdi_files(&text, base),
            "m3u" => m3u_files(&text, base),
            _ => Vec::new(),
        };
        for item in refs {
            keys.insert(path_key(&item));
        }
    }
    keys
}

fn cue_files(text: &str, base: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = strip_prefix_ignore_case(trimmed, "FILE ") else {
            continue;
        };
        if let Some(name) = quoted_or_token(rest.trim()) {
            if !name.is_empty() {
                files.push(base.join(name));
            }
        }
    }
    files
}

fn gdi_files(text: &str, base: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for line in text.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let name = quoted(trimmed).or_else(|| gdi_name(trimmed));
        if let Some(name) = name {
            if !name.is_empty() {
                files.push(base.join(name));
            }
        }
    }
    files
}

fn gdi_name(line: &str) -> Option<&str> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() >= 6 {
        Some(tokens[tokens.len() - 2])
    } else {
        None
    }
}

fn m3u_files(text: &str, base: &Path) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            let path = Path::new(trimmed);
            if path.is_absolute() {
                Some(path.to_path_buf())
            } else {
                Some(base.join(path))
            }
        })
        .collect()
}

fn quoted_or_token(value: &str) -> Option<&str> {
    if value.starts_with('"') {
        quoted(value)
    } else {
        value.split_whitespace().next()
    }
}

fn quoted(value: &str) -> Option<&str> {
    let start = value.find('"')?;
    let rest = &value[start + 1..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn strip_prefix_ignore_case<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    if value.len() >= prefix.len() && value[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&value[prefix.len()..])
    } else {
        None
    }
}

fn read_text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn extension_matches(path: &Path, extensions: &[&str]) -> bool {
    let Some(ext) = extension(path) else {
        return false;
    };
    extensions.iter().any(|item| ext.eq_ignore_ascii_case(item))
}

fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
}

fn is_hidden(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const HIDDEN: u32 = 0x2;
        if let Ok(meta) = fs::symlink_metadata(path) {
            if meta.file_attributes() & HIDDEN != 0 {
                return true;
            }
        }
    }
    let _ = path;
    false
}

fn is_reparse(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if let Ok(meta) = fs::symlink_metadata(path) {
            return meta.file_attributes() & REPARSE_POINT != 0;
        }
    }
    path.is_symlink()
}

#[cfg(test)]
mod tests {
    use super::{clean_title, collect, path_key};
    use std::collections::HashSet;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!("launcher-scan-{name}-{}-{nanos}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn title_drops_region_and_brackets() {
        assert_eq!(clean_title("Super Mario World (USA) [!]"), "Super Mario World");
        assert_eq!(clean_title("Chrono_Trigger_(Brazil)"), "Chrono Trigger");
    }

    #[test]
    fn title_keeps_disc_markers() {
        assert_eq!(clean_title("Final Fantasy VII (Disc 1)"), "Final Fantasy VII (Disc 1)");
        assert_eq!(clean_title("Final_Fantasy_VII_(Disco_2)"), "Final Fantasy VII (Disco 2)");
        assert_eq!(clean_title("Game (USA) (CD 1)"), "Game (CD 1)");
    }

    #[test]
    fn cue_leaves_out_the_bin_it_cites() {
        let dir = TempDir::new("cue");
        fs::write(dir.path().join("Final Fantasy VII.cue"), "FILE \"Final Fantasy VII.bin\" BINARY\n").unwrap();
        fs::write(dir.path().join("Final Fantasy VII.bin"), "bin").unwrap();
        fs::write(dir.path().join("Other.iso"), "iso").unwrap();
        let scan = collect(dir.path(), "pcsx2", &HashSet::new()).unwrap();
        let names = names_of(&scan.found);
        assert!(names.contains(&"Final Fantasy VII.cue".to_string()));
        assert!(names.contains(&"Other.iso".to_string()));
        assert!(!names.iter().any(|name| name.ends_with(".bin")));
        assert_eq!(scan.found.iter().find(|item| item.path.ends_with(".cue")).unwrap().title, "Final Fantasy VII");
    }

    #[test]
    fn gdi_leaves_out_the_track_it_cites() {
        let dir = TempDir::new("gdi");
        fs::write(dir.path().join("Soulcalibur.gdi"), "1\n1 0 4 2352 \"Soulcalibur.chd\" 0\n").unwrap();
        fs::write(dir.path().join("Soulcalibur.chd"), "chd").unwrap();
        let scan = collect(dir.path(), "flycast", &HashSet::new()).unwrap();
        assert_eq!(scan.found.len(), 1);
        assert!(scan.found[0].path.ends_with(".gdi"));
    }

    #[test]
    fn m3u_leaves_out_the_discs_it_cites() {
        let dir = TempDir::new("m3u");
        fs::write(dir.path().join("Final Fantasy VII.m3u"), "Disc 1.chd\nDisc 2.chd\n").unwrap();
        fs::write(dir.path().join("Disc 1.chd"), "a").unwrap();
        fs::write(dir.path().join("Disc 2.chd"), "b").unwrap();
        let scan = collect(dir.path(), "duckstation", &HashSet::new()).unwrap();
        assert_eq!(scan.found.len(), 1);
        assert!(scan.found[0].path.ends_with(".m3u"));
        assert_eq!(scan.found[0].title, "Final Fantasy VII");
    }

    #[test]
    fn other_system_extension_is_ignored() {
        let dir = TempDir::new("ext");
        fs::write(dir.path().join("Game.iso"), "iso").unwrap();
        fs::write(dir.path().join("Game.gba"), "gba").unwrap();
        fs::create_dir_all(dir.path().join("bios")).unwrap();
        fs::write(dir.path().join("bios").join("SCPH1001.iso"), "bios").unwrap();
        let scan = collect(dir.path(), "pcsx2", &HashSet::new()).unwrap();
        assert_eq!(scan.found.len(), 1);
        assert!(scan.found[0].path.ends_with("Game.iso"));
    }

    #[test]
    fn repeated_path_is_skipped() {
        let dir = TempDir::new("dup");
        let file = dir.path().join("Game.iso");
        fs::write(&file, "iso").unwrap();
        let mut already = HashSet::new();
        already.insert(path_key(&file));
        let scan = collect(dir.path(), "pcsx2", &already).unwrap();
        assert!(scan.found.is_empty());
        assert_eq!(scan.skipped, 1);
    }

    fn names_of(found: &[super::FoundRom]) -> Vec<String> {
        found
            .iter()
            .map(|item| {
                Path::new(&item.path)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }
}
