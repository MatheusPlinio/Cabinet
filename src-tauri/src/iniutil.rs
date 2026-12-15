#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub section: String,
    pub key: String,
    pub value: String,
}

pub fn merge(original: &str, updates: &[Update]) -> String {
    let mut text = original.replace("\r\n", "\n").replace('\r', "\n");
    for update in updates {
        text = upsert(&text, &update.section, &update.key, &update.value);
    }
    text
}

fn upsert(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    if lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }

    let mut current = String::new();
    let mut section_at = None;
    let mut key_at = None;
    for (index, line) in lines.iter().enumerate() {
        if let Some(name) = section_name(line) {
            current = name;
            if current == section {
                section_at = Some(index);
            }
            continue;
        }
        if current == section {
            if let Some(found) = key_name(line) {
                if found == key {
                    key_at = Some(index);
                    break;
                }
            }
        }
    }

    if let Some(index) = key_at {
        lines[index] = replace_value(&lines[index], value);
        return finish(lines);
    }

    let insertion = format!("{key} = {value}");
    if let Some(start) = section_at {
        let mut end = lines.len();
        for (index, line) in lines.iter().enumerate().skip(start + 1) {
            if section_name(line).is_some() {
                end = index;
                break;
            }
        }
        lines.insert(end, insertion);
        return finish(lines);
    }

    if lines.last().is_some_and(|line| !line.is_empty()) {
        lines.push(String::new());
    }
    lines.push(format!("[{section}]"));
    lines.push(insertion);
    finish(lines)
}

fn finish(lines: Vec<String>) -> String {
    let mut text = lines.join("\n");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

fn section_name(line: &str) -> Option<String> {
    let head = line.trim().split('#').next().unwrap_or("").trim();
    if head.starts_with('[') && head.ends_with(']') && head.len() > 2 {
        Some(head[1..head.len() - 1].trim().to_string())
    } else {
        None
    }
}

fn key_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
        return None;
    }
    let (key, _) = trimmed.split_once('=')?;
    let key = key.trim();
    if key.is_empty() { None } else { Some(key.to_string()) }
}

fn replace_value(line: &str, value: &str) -> String {
    let Some((head, rest)) = line.split_once('=') else {
        return format!("{line} = {value}");
    };
    let comment = rest.find('#').map(|index| format!(" {}", rest[index..].trim())).unwrap_or_default();
    format!("{} = {value}{comment}", head.trim())
}

#[cfg(test)]
mod tests {
    use super::{merge, Update};

    fn update(section: &str, key: &str, value: &str) -> Update {
        Update { section: section.into(), key: key.into(), value: value.into() }
    }

    #[test]
    fn updates_one_key_and_keeps_the_rest() {
        let original = "[GPU]\nRenderer = OpenGL\nTrueColor = true\n\n[Audio]\nBackend = Cubeb\n";
        let merged = merge(original, &[update("GPU", "Renderer", "Vulkan")]);
        assert!(merged.contains("Renderer = Vulkan"));
        assert!(merged.contains("TrueColor = true"));
        assert!(merged.contains("[Audio]"));
        assert!(merged.contains("Backend = Cubeb"));
    }

    #[test]
    fn keeps_the_comment_on_the_same_line() {
        let original = "[Display\\Win]\nFullscreen:Enabled = FALSE # note\nVsync = FALSE\n";
        let merged = merge(original, &[update("Display\\Win", "Fullscreen:Enabled", "TRUE")]);
        assert!(merged.contains("Fullscreen:Enabled = TRUE # note"));
        assert!(merged.contains("Vsync = FALSE"));
    }

    #[test]
    fn appends_a_missing_section() {
        let merged = merge("", &[update("GPU", "Renderer", "Vulkan")]);
        assert!(merged.contains("[GPU]\n"));
        assert!(merged.contains("Renderer = Vulkan\n"));
    }

    #[test]
    fn inserts_a_key_before_the_next_section() {
        let original = "[GPU]\nTrueColor = true\n[Audio]\nBackend = Cubeb\n";
        let merged = merge(original, &[update("GPU", "Renderer", "Vulkan")]);
        let gpu = merged.find("[GPU]").unwrap();
        let renderer = merged.find("Renderer = Vulkan").unwrap();
        let audio = merged.find("[Audio]").unwrap();
        assert!(gpu < renderer && renderer < audio);
    }
}
