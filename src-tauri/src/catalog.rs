use crate::iniutil::Update;
use crate::models::EmulatorOptions;

pub struct Choice {
    pub id: &'static str,
    pub label: &'static str,
}

pub struct Spec {
    pub id: &'static str,
    pub owner: &'static str,
    pub repo: &'static str,
    pub exe_name: &'static str,
    pub marker: Option<&'static str>,
}

pub struct Settings {
    pub renderers: &'static [Choice],
    pub scales: &'static [u8],
    pub aspects: &'static [Choice],
    pub filters: &'static [Choice],
    pub crops: &'static [Choice],
    pub display_scales: &'static [Choice],
    pub dithering: &'static [Choice],
    pub pgxp: bool,
    pub anisotropic: &'static [Choice],
    pub deinterlace: &'static [Choice],
    pub audio_backends: &'static [Choice],
    pub audio_rates: &'static [u32],
    pub audio_buffers: &'static [u16],
    pub audio_sync: &'static [Choice],
    pub volume: bool,
    pub bios: bool,
    pub vsync: bool,
    pub fullscreen: bool,
    pub integer_scale: bool,
    pub interpolation: &'static [Choice],
    pub mute: bool,
}

pub struct RemoteAsset {
    pub name: String,
    pub url: String,
    pub digest: Option<String>,
}

const DUCK_RENDERERS: &[Choice] = &[
    Choice { id: "Automatic", label: "Automático" },
    Choice { id: "Vulkan", label: "Vulkan" },
    Choice { id: "Direct3D 12", label: "Direct3D 12" },
    Choice { id: "Direct3D 11", label: "Direct3D 11" },
    Choice { id: "OpenGL", label: "OpenGL" },
    Choice { id: "Software", label: "Software" },
];

const DUCK_ASPECTS: &[Choice] = &[
    Choice { id: "Auto", label: "Automática" },
    Choice { id: "4:3", label: "4:3" },
    Choice { id: "16:9", label: "16:9" },
];

const DUCK_FILTERS: &[Choice] = &[
    Choice { id: "Nearest", label: "Nítido" },
    Choice { id: "Bilinear", label: "Bilinear" },
    Choice { id: "xBR", label: "xBR" },
];

const DUCK_BACKENDS: &[Choice] = &[
    Choice { id: "Cubeb", label: "Cubeb" },
    Choice { id: "XAudio2", label: "XAudio2" },
];

const PCSX_RENDERERS: &[Choice] = &[
    Choice { id: "-1", label: "Automático" },
    Choice { id: "14", label: "Vulkan" },
    Choice { id: "15", label: "Direct3D 12" },
    Choice { id: "3", label: "Direct3D 11" },
    Choice { id: "12", label: "OpenGL" },
    Choice { id: "13", label: "Software" },
];

const PCSX_ASPECTS: &[Choice] = &[
    Choice { id: "Auto 4:3/3:2", label: "Automática" },
    Choice { id: "4:3", label: "4:3" },
    Choice { id: "16:9", label: "16:9" },
    Choice { id: "Stretch", label: "Esticada" },
];

const PCSX_FILTERS: &[Choice] = &[
    Choice { id: "2", label: "Como o console" },
    Choice { id: "0", label: "Sem filtro" },
    Choice { id: "1", label: "Bilinear" },
];

const PCSX_BACKENDS: &[Choice] = &[
    Choice { id: "Cubeb", label: "Cubeb" },
    Choice { id: "SDL", label: "SDL" },
];

const SNES_RENDERERS: &[Choice] = &[
    Choice { id: "1", label: "Direct3D" },
    Choice { id: "2", label: "OpenGL" },
];

const SNES_ASPECTS: &[Choice] = &[
    Choice { id: "8:7", label: "8:7" },
    Choice { id: "4:3", label: "4:3" },
    Choice { id: "esticar", label: "Esticada" },
];

const SNES_FILTERS: &[Choice] = &[
    Choice { id: "nearest", label: "Nítido" },
    Choice { id: "bilinear", label: "Bilinear" },
];

const SNES_BACKENDS: &[Choice] = &[
    Choice { id: "4", label: "XAudio2" },
    Choice { id: "0", label: "DirectSound" },
];

const DUCK_CROPS: &[Choice] = &[
    Choice { id: "None", label: "Nenhum" },
    Choice { id: "Overscan", label: "Overscan" },
    Choice { id: "Borders", label: "Bordas" },
];

const DUCK_DISPLAY_SCALES: &[Choice] = &[
    Choice { id: "Nearest", label: "Nítido" },
    Choice { id: "NearestInteger", label: "Nítido, escala inteira" },
    Choice { id: "BilinearSmooth", label: "Filtro linear" },
    Choice { id: "BilinearInteger", label: "Filtro linear, escala inteira" },
    Choice { id: "BilinearSharp", label: "Linear nítido" },
    Choice { id: "Lanczos", label: "Lanczos" },
];

const DUCK_DITHER: &[Choice] = &[
    Choice { id: "Unscaled", label: "Sem dither" },
    Choice { id: "Scaled", label: "Dither em escala" },
    Choice { id: "TrueColor", label: "Cor verdadeira" },
    Choice { id: "TrueColorFull", label: "Cor verdadeira completa" },
];

const PCSX_ANISO: &[Choice] = &[
    Choice { id: "0", label: "Desligado" },
    Choice { id: "2", label: "2x" },
    Choice { id: "4", label: "4x" },
    Choice { id: "8", label: "8x" },
    Choice { id: "16", label: "16x" },
];

const PCSX_DEINTERLACE: &[Choice] = &[
    Choice { id: "0", label: "Automático" },
    Choice { id: "1", label: "Desligado" },
    Choice { id: "2", label: "Weave" },
    Choice { id: "4", label: "Bob" },
    Choice { id: "6", label: "Mistura" },
    Choice { id: "8", label: "Adaptativo" },
];

const PCSX_SYNC: &[Choice] = &[
    Choice { id: "TimeStretch", label: "Esticar o tempo" },
    Choice { id: "Disabled", label: "Desligada" },
];

const SNES_INTERP: &[Choice] = &[
    Choice { id: "0", label: "Nenhuma" },
    Choice { id: "1", label: "Linear" },
    Choice { id: "2", label: "Gaussiana" },
    Choice { id: "3", label: "Cúbica" },
    Choice { id: "4", label: "Sinc" },
];

const SCALES: &[u8] = &[1, 2, 3, 4, 5, 6];
const DUCK_BUFFERS: &[u16] = &[25, 50, 80, 100];
const PCSX_BUFFERS: &[u16] = &[50, 80, 100, 150];
const SNES_RATES: &[u32] = &[48000, 44100, 32000];
const SNES_BUFFERS: &[u16] = &[32, 64, 128];

const SPECS: &[Spec] = &[
    Spec {
        id: "duckstation",
        owner: "stenzek",
        repo: "duckstation",
        exe_name: "duckstation-qt-x64-ReleaseLTCG.exe",
        marker: Some("portable.txt"),
    },
    Spec {
        id: "pcsx2",
        owner: "PCSX2",
        repo: "pcsx2",
        exe_name: "pcsx2-qt.exe",
        marker: Some("portable.ini"),
    },
    Spec {
        id: "snes9x",
        owner: "snes9xgit",
        repo: "snes9x",
        exe_name: "snes9x-x64.exe",
        marker: None,
    },
];

const DUCK_SETTINGS: Settings = Settings {
    renderers: DUCK_RENDERERS,
    scales: SCALES,
    aspects: DUCK_ASPECTS,
    filters: DUCK_FILTERS,
    crops: DUCK_CROPS,
    display_scales: DUCK_DISPLAY_SCALES,
    dithering: DUCK_DITHER,
    pgxp: true,
    anisotropic: &[],
    deinterlace: &[],
    audio_backends: DUCK_BACKENDS,
    audio_rates: &[],
    audio_buffers: DUCK_BUFFERS,
    audio_sync: &[],
    volume: true,
    bios: true,
    vsync: true,
    fullscreen: true,
    integer_scale: false,
    interpolation: &[],
    mute: false,
};

const PCSX_SETTINGS: Settings = Settings {
    renderers: PCSX_RENDERERS,
    scales: SCALES,
    aspects: PCSX_ASPECTS,
    filters: PCSX_FILTERS,
    crops: &[],
    display_scales: &[],
    dithering: &[],
    pgxp: false,
    anisotropic: PCSX_ANISO,
    deinterlace: PCSX_DEINTERLACE,
    audio_backends: PCSX_BACKENDS,
    audio_rates: &[],
    audio_buffers: PCSX_BUFFERS,
    audio_sync: PCSX_SYNC,
    volume: true,
    bios: true,
    vsync: true,
    fullscreen: true,
    integer_scale: false,
    interpolation: &[],
    mute: false,
};

const SNES_SETTINGS: Settings = Settings {
    renderers: SNES_RENDERERS,
    scales: &[],
    aspects: SNES_ASPECTS,
    filters: SNES_FILTERS,
    crops: &[],
    display_scales: &[],
    dithering: &[],
    pgxp: false,
    anisotropic: &[],
    deinterlace: &[],
    audio_backends: SNES_BACKENDS,
    audio_rates: SNES_RATES,
    audio_buffers: SNES_BUFFERS,
    audio_sync: &[],
    volume: true,
    bios: false,
    vsync: true,
    fullscreen: true,
    integer_scale: true,
    interpolation: SNES_INTERP,
    mute: true,
};

pub fn specs() -> &'static [Spec] {
    SPECS
}

pub fn find(id: &str) -> Option<&'static Spec> {
    SPECS.iter().find(|spec| spec.id == id)
}

pub fn settings(id: &str) -> Option<&'static Settings> {
    match id {
        "duckstation" => Some(&DUCK_SETTINGS),
        "pcsx2" => Some(&PCSX_SETTINGS),
        "snes9x" => Some(&SNES_SETTINGS),
        _ => None,
    }
}

pub fn accepts_asset(id: &str, name: &str) -> bool {
    match id {
        "duckstation" => name == "duckstation-windows-x64-release.zip",
        "pcsx2" => name.ends_with("windows-x64-Qt.7z") && !name.contains("symbols"),
        "snes9x" => name.ends_with("win32-x64.zip"),
        _ => false,
    }
}

pub fn choose_asset<'a>(id: &str, assets: &'a [RemoteAsset]) -> Result<&'a RemoteAsset, String> {
    if find(id).is_none() {
        return Err("Emulador desconhecido.".into());
    }
    let matches: Vec<&RemoteAsset> = assets.iter().filter(|asset| accepts_asset(id, &asset.name)).collect();
    if matches.is_empty() {
        return Err("O release oficial não tem o pacote para Windows.".into());
    }
    if matches.len() > 1 {
        return Err("O release oficial tem mais de um pacote compatível.".into());
    }
    Ok(matches[0])
}

const SNES9X_163_WIN64_SHA256: &str = "e2bd103819051eae57d163cdbbf6b3b92db73fdd4a6a0ee6a939e507eaa95db8";

fn pinned_sha256(profile_id: &str, asset_name: &str) -> Option<&'static str> {
    if profile_id == "snes9x" && asset_name == "snes9x-1.63-win32-x64.zip" {
        Some(SNES9X_163_WIN64_SHA256)
    } else {
        None
    }
}

pub fn expected_sha256(profile_id: &str, asset_name: &str, digest: Option<&str>) -> Result<String, String> {
    if let Some(digest) = digest.map(str::trim).filter(|value| !value.is_empty()) {
        let Some(hex) = digest.strip_prefix("sha256:") else {
            return Err("O release não publicou a conferência do arquivo.".into());
        };
        if hex.len() != 64 || !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return Err("O release não publicou a conferência do arquivo.".into());
        }
        let published = hex.to_ascii_lowercase();
        if let Some(pinned) = pinned_sha256(profile_id, asset_name) {
            if published != pinned {
                return Err("A conferência do release não confere.".into());
            }
        }
        return Ok(published);
    }
    pinned_sha256(profile_id, asset_name)
        .map(str::to_string)
        .ok_or_else(|| "O release não publicou a conferência do arquivo.".to_string())
}

pub fn patches(profile_id: &str, options: &EmulatorOptions) -> Vec<Update> {
    let mut updates = Vec::new();
    match profile_id {
        "duckstation" => duckstation(&mut updates, options),
        "pcsx2" => pcsx2(&mut updates, options),
        "snes9x" => snes9x(&mut updates, options),
        _ => {}
    }
    updates
}

fn push(updates: &mut Vec<Update>, section: &str, key: &str, value: impl Into<String>) {
    updates.push(Update { section: section.into(), key: key.into(), value: value.into() });
}

fn duckstation(updates: &mut Vec<Update>, options: &EmulatorOptions) {
    push(updates, "Main", "StartFullscreen", flag(options.fullscreen));
    push(updates, "Display", "VSync", flag(options.vsync));
    if let Some(aspect) = options.aspect.as_deref() {
        push(updates, "Display", "AspectRatio", aspect);
    }
    if let Some(renderer) = options.renderer.as_deref() {
        push(updates, "GPU", "Renderer", renderer);
    }
    if let Some(scale) = options.scale {
        push(updates, "GPU", "ResolutionScale", scale.to_string());
    }
    if let Some(filter) = options.texture_filter.as_deref() {
        push(updates, "GPU", "TextureFilter", filter);
    }
    if let Some(crop) = options.crop.as_deref() {
        push(updates, "Display", "CropMode", crop);
    }
    if let Some(scaling) = options.display_scale.as_deref() {
        push(updates, "Display", "Scaling", scaling);
    }
    if let Some(dither) = options.dithering.as_deref() {
        push(updates, "GPU", "DitheringMode", dither);
    }
    if let Some(pgxp) = options.pgxp {
        push(updates, "GPU", "PGXPEnable", flag(pgxp));
        if pgxp {
            push(updates, "GPU", "PGXPCulling", "true");
            push(updates, "GPU", "PGXPTextureCorrection", "true");
        }
    }
    if let Some(volume) = options.volume {
        push(updates, "Audio", "OutputVolume", volume.to_string());
    }
    if let Some(backend) = options.audio_backend.as_deref() {
        push(updates, "Audio", "Backend", backend);
    }
    if let Some(buffer) = options.audio_buffer {
        push(updates, "Audio", "BufferMS", buffer.to_string());
    }
}

fn pcsx2(updates: &mut Vec<Update>, options: &EmulatorOptions) {
    push(updates, "UI", "StartFullscreen", flag(options.fullscreen));
    push(updates, "EmuCore/GS", "VsyncEnable", flag(options.vsync));
    if let Some(renderer) = options.renderer.as_deref() {
        push(updates, "EmuCore/GS", "Renderer", renderer);
    }
    if let Some(scale) = options.scale {
        push(updates, "EmuCore/GS", "upscale_multiplier", scale.to_string());
    }
    if let Some(aspect) = options.aspect.as_deref() {
        push(updates, "EmuCore/GS", "AspectRatio", aspect);
    }
    if let Some(filter) = options.texture_filter.as_deref() {
        push(updates, "EmuCore/GS", "filter", filter);
    }
    if let Some(aniso) = options.anisotropic.as_deref() {
        push(updates, "EmuCore/GS", "MaxAnisotropy", aniso);
    }
    if let Some(mode) = options.deinterlace.as_deref() {
        push(updates, "EmuCore/GS", "deinterlace_mode", mode);
    }
    if let Some(volume) = options.volume {
        push(updates, "SPU2/Output", "StandardVolume", volume.to_string());
    }
    if let Some(backend) = options.audio_backend.as_deref() {
        push(updates, "SPU2/Output", "Backend", backend);
    }
    if let Some(buffer) = options.audio_buffer {
        push(updates, "SPU2/Output", "BufferMS", buffer.to_string());
    }
    if let Some(sync) = options.audio_sync.as_deref() {
        push(updates, "SPU2/Output", "SyncMode", sync);
    }
    let bios = options
        .bios_path
        .as_deref()
        .and_then(|path| std::path::Path::new(path).file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("");
    push(updates, "Filenames", "BIOS", bios);
}

fn snes9x(updates: &mut Vec<Update>, options: &EmulatorOptions) {
    push(updates, "Display\\Win", "Fullscreen:Enabled", snes_flag(options.fullscreen));
    push(updates, "Display\\Win", "Vsync", snes_flag(options.vsync));
    if let Some(renderer) = options.renderer.as_deref() {
        push(updates, "Display\\Win", "OutputMethod", renderer);
    }
    if let Some(aspect) = options.aspect.as_deref() {
        push(updates, "Display\\Win", "Stretch:Enabled", "TRUE");
        match aspect {
            "8:7" => {
                push(updates, "Display\\Win", "Stretch:MaintainAspectRatio", "TRUE");
                push(updates, "Display\\Win", "Stretch:AspectRatioBaseWidth", "256");
            }
            "4:3" => {
                push(updates, "Display\\Win", "Stretch:MaintainAspectRatio", "TRUE");
                push(updates, "Display\\Win", "Stretch:AspectRatioBaseWidth", "299");
            }
            _ => push(updates, "Display\\Win", "Stretch:MaintainAspectRatio", "FALSE"),
        }
    }
    if let Some(filter) = options.texture_filter.as_deref() {
        let enabled = if filter == "bilinear" { "TRUE" } else { "FALSE" };
        push(updates, "Display\\Win", "Stretch:BilinearFilter", enabled);
    }
    if let Some(integer) = options.integer_scale {
        push(updates, "Display\\Win", "Stretch:IntegerScaling", snes_flag(integer));
    }
    if let Some(volume) = options.volume {
        push(updates, "Sound\\Win", "VolumeRegular", volume.to_string());
    }
    if let Some(backend) = options.audio_backend.as_deref() {
        push(updates, "Sound\\Win", "SoundDriver", backend);
    }
    if let Some(rate) = options.audio_rate {
        push(updates, "Sound", "Rate", rate.to_string());
    }
    if let Some(buffer) = options.audio_buffer {
        push(updates, "Sound\\Win", "BufferSize", buffer.to_string());
    }
    if let Some(method) = options.interpolation.as_deref() {
        push(updates, "Sound", "InterpolationMethod", method);
    }
    if let Some(mute) = options.mute {
        push(updates, "Sound", "Mute", snes_flag(mute));
    }
}

fn flag(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}

fn snes_flag(on: bool) -> &'static str {
    if on { "TRUE" } else { "FALSE" }
}

#[cfg(test)]
mod tests {
    use super::{choose_asset, expected_sha256, patches, RemoteAsset};
    use crate::models::EmulatorOptions;

    fn asset(name: &str) -> RemoteAsset {
        RemoteAsset { name: name.into(), url: format!("https://github.com/{name}"), digest: Some(format!("sha256:{:064x}", 1)) }
    }

    #[test]
    fn chooses_the_portable_archive() {
        let duck = vec![asset("duckstation-windows-x64-installer.exe"), asset("duckstation-windows-x64-release.zip")];
        assert_eq!(choose_asset("duckstation", &duck).unwrap().name, "duckstation-windows-x64-release.zip");

        let pcsx = vec![
            asset("pcsx2-v2.4.0-windows-x64-Qt-symbols.7z"),
            asset("pcsx2-v2.4.0-windows-x64-Qt.7z"),
        ];
        assert_eq!(choose_asset("pcsx2", &pcsx).unwrap().name, "pcsx2-v2.4.0-windows-x64-Qt.7z");

        let snes = vec![asset("snes9x-1.63-win32.zip"), asset("snes9x-1.63-win32-x64.zip")];
        assert_eq!(choose_asset("snes9x", &snes).unwrap().name, "snes9x-1.63-win32-x64.zip");
    }

    #[test]
    fn rejects_a_digest_that_is_not_sha256() {
        assert!(expected_sha256("pcsx2", "pcsx2-v2.4.0-windows-x64-Qt.7z", None).is_err());
        assert!(expected_sha256("pcsx2", "pcsx2-v2.4.0-windows-x64-Qt.7z", Some("md5:abcd")).is_err());
        assert_eq!(
            expected_sha256("pcsx2", "pcsx2-v2.4.0-windows-x64-Qt.7z", Some(&format!("sha256:{:064X}", 10))).unwrap(),
            format!("{:064x}", 10)
        );
    }

    #[test]
    fn snes9x_uses_the_pinned_hash_when_the_release_omits_it() {
        let pinned = expected_sha256("snes9x", "snes9x-1.63-win32-x64.zip", None).unwrap();
        assert_eq!(pinned, "e2bd103819051eae57d163cdbbf6b3b92db73fdd4a6a0ee6a939e507eaa95db8");
        assert!(expected_sha256("snes9x", "snes9x-1.64-win32-x64.zip", None).is_err());
        assert!(expected_sha256("snes9x", "snes9x-1.63-win32-x64.zip", Some("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")).is_err());
        assert_eq!(
            expected_sha256("snes9x", "snes9x-1.63-win32-x64.zip", Some("sha256:E2BD103819051EAE57D163CDBBF6B3B92DB73FDD4A6A0EE6A939E507EAA95DB8")).unwrap(),
            pinned
        );
    }

    #[test]
    fn duckstation_patch_lists_video_and_audio() {
        let mut options = EmulatorOptions::default();
        options.fullscreen = true;
        options.vsync = false;
        options.renderer = Some("Vulkan".into());
        options.scale = Some(2);
        options.volume = Some(40);
        options.display_scale = Some("BilinearInteger".into());
        options.pgxp = Some(true);
        let updates = patches("duckstation", &options);
        assert!(updates.iter().any(|item| item.section == "GPU" && item.key == "Renderer" && item.value == "Vulkan"));
        assert!(updates.iter().any(|item| item.section == "GPU" && item.key == "ResolutionScale" && item.value == "2"));
        assert!(updates.iter().any(|item| item.section == "Audio" && item.key == "OutputVolume" && item.value == "40"));
        assert!(updates.iter().any(|item| item.section == "Main" && item.key == "StartFullscreen" && item.value == "true"));
        assert!(updates.iter().any(|item| item.section == "Display" && item.key == "VSync" && item.value == "false"));
        assert!(updates.iter().any(|item| item.section == "Display" && item.key == "Scaling" && item.value == "BilinearInteger"));
        assert!(updates.iter().any(|item| item.section == "GPU" && item.key == "PGXPEnable" && item.value == "true"));
    }
}
