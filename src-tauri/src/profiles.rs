use serde::Serialize;

#[derive(Clone, Copy)]
pub enum FullscreenMode {
    None,
    Flag(&'static str),
    Dolphin,
    Flycast,
}

#[derive(Clone, Copy)]
pub enum VsyncMode {
    None,
    Dolphin,
    Xenia,
    RetroArch,
}

#[derive(Clone, Copy)]
pub enum ScaleMode {
    None,
    Dolphin,
}

#[derive(Clone, Copy)]
pub enum RendererMode {
    None,
    Dolphin,
    Xenia,
    RetroArch,
}

#[derive(Clone, Copy)]
pub enum ControllerMode {
    Builtin,
    Dolphin,
    RetroArch,
}

pub struct RendererChoice {
    pub id: &'static str,
    pub label: &'static str,
}

pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub platform: &'static str,
    pub template: &'static str,
    pub fullscreen: FullscreenMode,
    pub vsync: VsyncMode,
    pub scale: ScaleMode,
    pub renderers: &'static [RendererChoice],
    pub renderer: RendererMode,
    pub core: bool,
    pub controller: ControllerMode,
    pub controller_note: &'static str,
}

const DOLPHIN_RENDERERS: &[RendererChoice] = &[
    RendererChoice { id: "Vulkan", label: "Vulkan" },
    RendererChoice { id: "D3D12", label: "Direct3D 12" },
    RendererChoice { id: "D3D11", label: "Direct3D 11" },
    RendererChoice { id: "OGL", label: "OpenGL" },
];

const XENIA_RENDERERS: &[RendererChoice] = &[
    RendererChoice { id: "d3d12", label: "Direct3D 12" },
    RendererChoice { id: "vulkan", label: "Vulkan" },
];

const RETROARCH_RENDERERS: &[RendererChoice] = &[
    RendererChoice { id: "vulkan", label: "Vulkan" },
    RendererChoice { id: "d3d12", label: "Direct3D 12" },
    RendererChoice { id: "d3d11", label: "Direct3D 11" },
    RendererChoice { id: "glcore", label: "OpenGL" },
];

const BUILTIN_NOTE: &str = "Este emulador usa o controle XInput na configuração dele. O jogo abre mesmo sem controle.";
const DOLPHIN_NOTE: &str = "O controle detectado entra como controle de GameCube ao jogar.";
const RETROARCH_NOTE: &str = "O controle detectado entra no RetroArch ao jogar.";

const PROFILES: &[Profile] = &[
    Profile {
        id: "pcsx2",
        name: "PCSX2",
        platform: "PlayStation 2",
        template: r#"-batch "{rom}""#,
        fullscreen: FullscreenMode::Flag("-fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "duckstation",
        name: "DuckStation",
        platform: "PlayStation",
        template: r#"-batch "{rom}""#,
        fullscreen: FullscreenMode::Flag("-fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "dolphin",
        name: "Dolphin",
        platform: "GameCube e Wii",
        template: r#"-b -e "{rom}""#,
        fullscreen: FullscreenMode::Dolphin,
        vsync: VsyncMode::Dolphin,
        scale: ScaleMode::Dolphin,
        renderers: DOLPHIN_RENDERERS,
        renderer: RendererMode::Dolphin,
        core: false,
        controller: ControllerMode::Dolphin,
        controller_note: DOLPHIN_NOTE,
    },
    Profile {
        id: "ppsspp",
        name: "PPSSPP",
        platform: "PSP",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("--fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "retroarch",
        name: "RetroArch",
        platform: "RetroArch",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("-f"),
        vsync: VsyncMode::RetroArch,
        scale: ScaleMode::None,
        renderers: RETROARCH_RENDERERS,
        renderer: RendererMode::RetroArch,
        core: true,
        controller: ControllerMode::RetroArch,
        controller_note: RETROARCH_NOTE,
    },
    Profile {
        id: "melonds",
        name: "melonDS",
        platform: "Nintendo DS",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("--fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "mgba",
        name: "mGBA",
        platform: "Game Boy Advance",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("-f"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "flycast",
        name: "Flycast",
        platform: "Dreamcast",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flycast,
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "rpcs3",
        name: "RPCS3",
        platform: "PlayStation 3",
        template: r#"--no-gui "{rom}""#,
        fullscreen: FullscreenMode::Flag("--fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "azahar",
        name: "Azahar",
        platform: "Nintendo 3DS",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("-f"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "mesen",
        name: "Mesen",
        platform: "NES e SNES",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("--fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "snes9x",
        name: "Snes9x",
        platform: "Super Nintendo",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::None,
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "xemu",
        name: "xemu",
        platform: "Xbox",
        template: r#"-dvd_path "{rom}""#,
        fullscreen: FullscreenMode::None,
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "xenia",
        name: "Xenia Canary",
        platform: "Xbox 360",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::None,
        vsync: VsyncMode::Xenia,
        scale: ScaleMode::None,
        renderers: XENIA_RENDERERS,
        renderer: RendererMode::Xenia,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
    Profile {
        id: "ryujinx",
        name: "Ryujinx",
        platform: "Nintendo Switch",
        template: r#""{rom}""#,
        fullscreen: FullscreenMode::Flag("--fullscreen"),
        vsync: VsyncMode::None,
        scale: ScaleMode::None,
        renderers: &[],
        renderer: RendererMode::None,
        core: false,
        controller: ControllerMode::Builtin,
        controller_note: BUILTIN_NOTE,
    },
];

pub fn find(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|profile| profile.id == id)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RendererInfo {
    pub id: String,
    pub label: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInfo {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub template: String,
    pub fullscreen: bool,
    pub vsync: bool,
    pub scale: bool,
    pub renderers: Vec<RendererInfo>,
    pub core: bool,
    pub controller: String,
    pub controller_note: String,
    pub scales: Vec<u8>,
    pub aspects: Vec<RendererInfo>,
    pub filters: Vec<RendererInfo>,
    pub audio_backends: Vec<RendererInfo>,
    pub audio_rates: Vec<u32>,
    pub audio_buffers: Vec<u16>,
    pub volume: bool,
    pub bios: bool,
    pub crops: Vec<RendererInfo>,
    pub display_scales: Vec<RendererInfo>,
    pub dithering: Vec<RendererInfo>,
    pub pgxp: bool,
    pub anisotropic: Vec<RendererInfo>,
    pub deinterlace: Vec<RendererInfo>,
    pub audio_sync: Vec<RendererInfo>,
    pub integer_scale: bool,
    pub interpolation: Vec<RendererInfo>,
    pub mute: bool,
}

pub fn list() -> Vec<ProfileInfo> {
    PROFILES.iter().map(info).collect()
}

fn info(profile: &Profile) -> ProfileInfo {
    let settings = crate::catalog::settings(profile.id);
    let renderers = if let Some(settings) = settings.filter(|item| !item.renderers.is_empty()) {
        named(settings.renderers)
    } else {
        profile
            .renderers
            .iter()
            .map(|choice| RendererInfo {
                id: choice.id.to_string(),
                label: choice.label.to_string(),
            })
            .collect()
    };
    ProfileInfo {
        id: profile.id.to_string(),
        name: profile.name.to_string(),
        platform: profile.platform.to_string(),
        template: profile.template.to_string(),
        fullscreen: !matches!(profile.fullscreen, FullscreenMode::None) || settings.is_some_and(|item| item.fullscreen),
        vsync: !matches!(profile.vsync, VsyncMode::None) || settings.is_some_and(|item| item.vsync),
        scale: matches!(profile.scale, ScaleMode::Dolphin),
        renderers,
        core: profile.core,
        controller: match profile.controller {
            ControllerMode::Builtin => "builtin",
            ControllerMode::Dolphin => "dolphin",
            ControllerMode::RetroArch => "retroarch",
        }
        .to_string(),
        controller_note: profile.controller_note.to_string(),
        scales: settings.map(|item| item.scales.to_vec()).unwrap_or_default(),
        aspects: settings.map(|item| named(item.aspects)).unwrap_or_default(),
        filters: settings.map(|item| named(item.filters)).unwrap_or_default(),
        audio_backends: settings.map(|item| named(item.audio_backends)).unwrap_or_default(),
        audio_rates: settings.map(|item| item.audio_rates.to_vec()).unwrap_or_default(),
        audio_buffers: settings.map(|item| item.audio_buffers.to_vec()).unwrap_or_default(),
        volume: settings.is_some_and(|item| item.volume),
        bios: settings.is_some_and(|item| item.bios),
        crops: settings.map(|item| named(item.crops)).unwrap_or_default(),
        display_scales: settings.map(|item| named(item.display_scales)).unwrap_or_default(),
        dithering: settings.map(|item| named(item.dithering)).unwrap_or_default(),
        pgxp: settings.is_some_and(|item| item.pgxp),
        anisotropic: settings.map(|item| named(item.anisotropic)).unwrap_or_default(),
        deinterlace: settings.map(|item| named(item.deinterlace)).unwrap_or_default(),
        audio_sync: settings.map(|item| named(item.audio_sync)).unwrap_or_default(),
        integer_scale: settings.is_some_and(|item| item.integer_scale),
        interpolation: settings.map(|item| named(item.interpolation)).unwrap_or_default(),
        mute: settings.is_some_and(|item| item.mute),
    }
}

fn named(items: &[crate::catalog::Choice]) -> Vec<RendererInfo> {
    items
        .iter()
        .map(|choice| RendererInfo {
            id: choice.id.to_string(),
            label: choice.label.to_string(),
        })
        .collect()
}
