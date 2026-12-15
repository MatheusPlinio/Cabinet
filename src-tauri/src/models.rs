use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub kind: String,
    pub exe_path: Option<String>,
    pub rom_path: Option<String>,
    pub emulator_id: Option<String>,
    pub arguments: Option<String>,
    pub working_dir: Option<String>,
    pub cover_path: Option<String>,
    pub favorite: bool,
    pub last_played_at: Option<String>,
    pub play_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInput {
    pub title: String,
    pub platform: String,
    pub kind: String,
    pub exe_path: Option<String>,
    pub rom_path: Option<String>,
    pub emulator_id: Option<String>,
    pub arguments: Option<String>,
    pub working_dir: Option<String>,
    pub cover_source: Option<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmulatorOptions {
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default = "enabled")]
    pub vsync: bool,
    #[serde(default)]
    pub scale: Option<u8>,
    #[serde(default)]
    pub renderer: Option<String>,
    #[serde(default)]
    pub core: Option<String>,
    #[serde(default = "enabled")]
    pub use_controller: bool,
    #[serde(default)]
    pub aspect: Option<String>,
    #[serde(default)]
    pub texture_filter: Option<String>,
    #[serde(default)]
    pub volume: Option<u8>,
    #[serde(default)]
    pub audio_backend: Option<String>,
    #[serde(default)]
    pub audio_rate: Option<u32>,
    #[serde(default)]
    pub audio_buffer: Option<u16>,
    #[serde(default)]
    pub bios_path: Option<String>,
    #[serde(default)]
    pub crop: Option<String>,
    #[serde(default)]
    pub display_scale: Option<String>,
    #[serde(default)]
    pub dithering: Option<String>,
    #[serde(default)]
    pub pgxp: Option<bool>,
    #[serde(default)]
    pub anisotropic: Option<String>,
    #[serde(default)]
    pub deinterlace: Option<String>,
    #[serde(default)]
    pub audio_sync: Option<String>,
    #[serde(default)]
    pub integer_scale: Option<bool>,
    #[serde(default)]
    pub interpolation: Option<String>,
    #[serde(default)]
    pub mute: Option<bool>,
}

fn enabled() -> bool {
    true
}

impl Default for EmulatorOptions {
    fn default() -> Self {
        Self {
            fullscreen: false,
            vsync: true,
            scale: None,
            renderer: None,
            core: None,
            use_controller: true,
            aspect: None,
            texture_filter: None,
            volume: None,
            audio_backend: None,
            audio_rate: None,
            audio_buffer: None,
            bios_path: None,
            crop: None,
            display_scale: None,
            dithering: None,
            pgxp: None,
            anisotropic: None,
            deinterlace: None,
            audio_sync: None,
            integer_scale: None,
            interpolation: None,
            mute: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Emulator {
    pub id: String,
    pub name: String,
    pub exe_path: String,
    pub arguments_template: String,
    pub working_dir: Option<String>,
    pub platform: String,
    pub profile_id: String,
    pub options: EmulatorOptions,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmulatorInput {
    pub name: String,
    pub exe_path: String,
    pub arguments_template: String,
    pub working_dir: Option<String>,
    pub platform: String,
    #[serde(default)]
    pub profile_id: String,
    #[serde(default)]
    pub options: EmulatorOptions,
}

#[derive(Debug, Clone)]
pub struct GameDraft {
    pub title: String,
    pub platform: String,
    pub kind: String,
    pub exe_path: Option<String>,
    pub rom_path: Option<String>,
    pub emulator_id: Option<String>,
    pub arguments: Option<String>,
    pub working_dir: Option<String>,
    pub cover_source: Option<String>,
    pub favorite: bool,
}

#[derive(Debug, Clone)]
pub struct EmulatorDraft {
    pub name: String,
    pub exe_path: String,
    pub arguments_template: String,
    pub working_dir: Option<String>,
    pub platform: String,
    pub profile_id: String,
    pub options: EmulatorOptions,
}

#[cfg(test)]
mod tests {
    use super::EmulatorOptions;

    #[test]
    fn empty_options_keep_controller_and_vsync_on() {
        let options: EmulatorOptions = serde_json::from_str("{}").unwrap();
        assert!(options.use_controller);
        assert!(options.vsync);
        assert!(!options.fullscreen);
        assert!(options.scale.is_none());
    }
}
