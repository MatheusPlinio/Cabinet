use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::models::{Emulator, EmulatorOptions, Game};
use crate::pad;
use crate::profiles::{self, ControllerMode, FullscreenMode, Profile, RendererMode, ScaleMode, VsyncMode};

const SHELLS: &[&str] = &[
    "cmd",
    "cmd.exe",
    "command.com",
    "powershell",
    "powershell.exe",
    "pwsh",
    "pwsh.exe",
    "wscript",
    "wscript.exe",
    "cscript",
    "cscript.exe",
    "bash",
    "bash.exe",
    "sh",
    "sh.exe",
];

const BLOCKED_EXTENSIONS: &[&str] = &["bat", "cmd", "ps1", "vbs", "js", "msi", "lnk"];

pub fn start(game: &Game, emulator: Option<&Emulator>, data_dir: &Path) -> Result<(), String> {
    match game.kind.as_str() {
        "native" => start_native(game),
        "emulated" => {
            let emulator = emulator.ok_or("Este jogo não tem emulador.")?;
            start_emulated(game, emulator, data_dir)
        }
        _ => Err("Tipo de jogo desconhecido.".into()),
    }
}

pub fn open_emulator(emulator: &Emulator) -> Result<(), String> {
    let exe = required_file(Some(&emulator.exe_path), "O emulador")?;
    ensure_direct_executable(&exe)?;
    crate::emuconfig::apply(&emulator.profile_id, &exe, &emulator.options)?;
    let mut command = Command::new(&exe);
    let dir = exe.parent().and_then(|path| path.to_str());
    apply_workdir(&mut command, dir)?;
    spawn(command, "o emulador")
}

fn start_native(game: &Game) -> Result<(), String> {
    let exe = required_file(game.exe_path.as_deref(), "O executável")?;
    ensure_direct_executable(&exe)?;
    let mut command = Command::new(&exe);
    command.args(split_args(game.arguments.as_deref().unwrap_or(""))?);
    apply_workdir(&mut command, game.working_dir.as_deref())?;
    spawn(command, "o jogo")
}

fn start_emulated(game: &Game, emulator: &Emulator, data_dir: &Path) -> Result<(), String> {
    let exe = required_file(Some(&emulator.exe_path), "O emulador")?;
    ensure_direct_executable(&exe)?;
    crate::emuconfig::apply(&emulator.profile_id, &exe, &emulator.options)?;
    let rom = required_file(game.rom_path.as_deref(), "A ROM")?;
    let template = normalize_template(&emulator.arguments_template)?;
    if let Some(core) = core_path(emulator) {
        if !Path::new(core).is_file() {
            return Err("O núcleo do RetroArch não foi encontrado.".into());
        }
    }
    let pad = if emulator.options.use_controller {
        pad::connected_index()
    } else {
        None
    };
    let assembled = assemble(&template, emulator, &rom.to_string_lossy(), pad)?;
    let mut args = assembled.args;
    if let Some(body) = assembled.config {
        fs::create_dir_all(data_dir).map_err(|_| "Não foi possível criar a pasta de dados.".to_string())?;
        let path = data_dir.join("retroarch-input.cfg");
        fs::write(&path, body).map_err(|_| "Não foi possível gravar as opções do RetroArch.".to_string())?;
        if !args.iter().any(|arg| arg == "--appendconfig") {
            args.push("--appendconfig".to_string());
            args.push(path.to_string_lossy().into_owned());
        }
    }
    let mut command = Command::new(&exe);
    command.args(args);
    let working_dir = game
        .working_dir
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .or(emulator.working_dir.as_deref());
    apply_workdir(&mut command, working_dir)?;
    spawn(command, "o emulador")
}

pub fn normalize_template(template: &str) -> Result<String, String> {
    let template = template.trim();
    let template = if template.is_empty() {
        "{rom}"
    } else {
        template
    };
    if !template.contains("{rom}") {
        return Err("Inclua {rom} no template. Esse token é o arquivo da ROM.".into());
    }
    split_args(template)?;
    Ok(template.to_string())
}

pub fn split_args(input: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    let mut quote = '"';

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == quote {
                in_quotes = false;
            } else {
                current.push(ch);
            }
        } else if ch == '"' || ch == '\'' {
            in_quotes = true;
            quote = ch;
        } else if ch.is_whitespace() {
            if !current.is_empty() {
                args.push(std::mem::take(&mut current));
            }
        } else {
            current.push(ch);
        }
    }

    if in_quotes {
        return Err("Feche as aspas dos argumentos.".into());
    }
    if !current.is_empty() {
        args.push(current);
    }
    Ok(args)
}

struct Assembled {
    args: Vec<String>,
    config: Option<String>,
}

fn core_path(emulator: &Emulator) -> Option<&str> {
    let profile = profiles::find(&emulator.profile_id)?;
    if !profile.core {
        return None;
    }
    emulator.options.core.as_deref().map(str::trim).filter(|value| !value.is_empty())
}

fn assemble(template: &str, emulator: &Emulator, rom: &str, pad: Option<u32>) -> Result<Assembled, String> {
    let template_args = expand_template(template, rom)?;
    let profile = profiles::find(&emulator.profile_id);
    let pad = if emulator.options.use_controller { pad } else { None };
    let Some(profile) = profile else {
        return Ok(Assembled { args: template_args, config: None });
    };

    let mut extra = Vec::new();
    let mut config_lines = Vec::new();
    push_graphics(&mut extra, &template_args, profile, &emulator.options, &mut config_lines);
    push_controller(&mut extra, &template_args, profile, pad, &mut config_lines);
    if let Some(core) = core_path(emulator) {
        if !has_exact(&template_args, &extra, "-L") && !has_exact(&template_args, &extra, "--libretro") {
            extra.insert(0, core.to_string());
            extra.insert(0, "-L".to_string());
        }
    }

    let mut args = extra;
    args.extend(template_args);
    let config = if config_lines.is_empty() {
        None
    } else {
        Some(format!("{}\n", config_lines.join("\n")))
    };
    Ok(Assembled { args, config })
}

fn push_graphics(
    extra: &mut Vec<String>,
    template_args: &[String],
    profile: &Profile,
    options: &EmulatorOptions,
    config_lines: &mut Vec<String>,
) {
    if options.fullscreen {
        match profile.fullscreen {
            FullscreenMode::None => {}
            FullscreenMode::Flag(flag) => {
                if !has_exact(template_args, extra, flag) {
                    extra.push(flag.to_string());
                }
            }
            FullscreenMode::Dolphin => {
                add_setting(extra, template_args, "-C", "Dolphin.Display.Fullscreen", "True");
            }
            FullscreenMode::Flycast => {
                add_setting(extra, template_args, "-config", "window:fullscreen", "yes");
            }
        }
    }

    match profile.vsync {
        VsyncMode::None => {}
        VsyncMode::Dolphin => {
            let value = if options.vsync { "True" } else { "False" };
            add_setting(extra, template_args, "-C", "Graphics.Hardware.VSync", value);
        }
        VsyncMode::Xenia => {
            let value = if options.vsync { "true" } else { "false" };
            add_setting(extra, template_args, "", "--vsync", value);
        }
        VsyncMode::RetroArch => {
            let value = if options.vsync { "true" } else { "false" };
            config_lines.push(format!("video_vsync = \"{value}\""));
        }
    }

    if let ScaleMode::Dolphin = profile.scale {
        if let Some(scale) = options.scale.filter(|scale| (1..=4).contains(scale)) {
            add_setting(
                extra,
                template_args,
                "-C",
                "Graphics.Settings.InternalResolution",
                &scale.to_string(),
            );
        }
    }

    if let Some(renderer) = options.renderer.as_deref().filter(|value| !value.is_empty()) {
        if profile.renderers.iter().any(|choice| choice.id == renderer) {
            match profile.renderer {
                RendererMode::None => {}
                RendererMode::Dolphin => {
                    add_setting(extra, template_args, "-C", "Dolphin.Core.GFXBackend", renderer);
                }
                RendererMode::Xenia => {
                    add_setting(extra, template_args, "", "--gpu", renderer);
                }
                RendererMode::RetroArch => {
                    config_lines.push(format!("video_driver = \"{renderer}\""));
                }
            }
        }
    }
}

fn push_controller(
    extra: &mut Vec<String>,
    template_args: &[String],
    profile: &Profile,
    pad: Option<u32>,
    config_lines: &mut Vec<String>,
) {
    let Some(index) = pad else {
        return;
    };
    match profile.controller {
        ControllerMode::Builtin => {}
        ControllerMode::Dolphin => {
            add_setting(
                extra,
                template_args,
                "-C",
                "GCPad.GCPad1.Device",
                &format!("XInput/{index}/Gamepad"),
            );
        }
        ControllerMode::RetroArch => {
            config_lines.push("input_joypad_driver = \"xinput\"".to_string());
            config_lines.push(format!("input_player1_joypad_index = \"{index}\""));
            config_lines.push("input_autodetect_enable = \"true\"".to_string());
        }
    }
}

fn add_setting(extra: &mut Vec<String>, template_args: &[String], flag: &str, key: &str, value: &str) {
    if has_setting(template_args, extra, key) {
        return;
    }
    let assignment = format!("{key}={value}");
    if flag.is_empty() {
        extra.push(assignment);
    } else {
        extra.push(flag.to_string());
        extra.push(assignment);
    }
}

fn has_exact(template_args: &[String], extra: &[String], flag: &str) -> bool {
    template_args.iter().chain(extra.iter()).any(|arg| arg == flag)
}

fn has_setting(template_args: &[String], extra: &[String], key: &str) -> bool {
    let prefix = format!("{key}=");
    template_args
        .iter()
        .chain(extra.iter())
        .any(|arg| arg == key || arg.starts_with(&prefix))
}

fn expand_template(template: &str, rom: &str) -> Result<Vec<String>, String> {
    let args = split_args(template)?;
    Ok(args
        .into_iter()
        .map(|token| token.replace("{rom}", rom))
        .collect())
}

fn ensure_direct_executable(path: &Path) -> Result<(), String> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if SHELLS.contains(&name.as_str()) {
        return Err("Esse lançamento não usa o shell do sistema.".into());
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if extension == "lnk" {
        return Err("Escolha o .exe, não o atalho.".into());
    }
    if BLOCKED_EXTENSIONS.contains(&extension.as_str()) {
        return Err("Use o executável do jogo, sem passar pelo shell.".into());
    }
    Ok(())
}

fn required_file(path: Option<&str>, label: &str) -> Result<PathBuf, String> {
    let text = path
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{label} não foi informado."))?;
    let path = PathBuf::from(text);
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!("{label} não foi encontrado."))
    }
}

fn apply_workdir(command: &mut Command, dir: Option<&str>) -> Result<(), String> {
    let Some(dir) = dir.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(());
    };
    let path = PathBuf::from(dir);
    if !path.is_dir() {
        return Err("A pasta de trabalho não foi encontrada.".into());
    }
    command.current_dir(path);
    Ok(())
}

fn spawn(mut command: Command, label: &str) -> Result<(), String> {
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Não foi possível iniciar {label}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{assemble, ensure_direct_executable, expand_template, split_args};
    use crate::models::{Emulator, EmulatorOptions};
    use std::path::Path;

    fn emulator(profile_id: &str, template: &str, options: EmulatorOptions) -> Emulator {
        Emulator {
            id: "emu".into(),
            name: "Teste".into(),
            exe_path: r"C:\Emulators\emu.exe".into(),
            arguments_template: template.into(),
            working_dir: None,
            platform: "Teste".into(),
            profile_id: profile_id.into(),
            options,
            created_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn keeps_windows_path_inside_quotes() {
        let args = split_args(r#""C:\Roms\My Game.iso" --fullscreen"#).unwrap();
        assert_eq!(args, vec![r"C:\Roms\My Game.iso", "--fullscreen"]);
    }

    #[test]
    fn rom_token_stays_one_argument() {
        let args = expand_template(r#"--fullscreen "{rom}""#, r"D:\Jogos\Final Fantasy.iso").unwrap();
        assert_eq!(
            args,
            vec![
                "--fullscreen".to_string(),
                r"D:\Jogos\Final Fantasy.iso".to_string()
            ]
        );
    }

    #[test]
    fn rejects_unclosed_quotes() {
        assert!(split_args("\"sem fechar").is_err());
    }

    #[test]
    fn rejects_shell_and_accepts_game_exe() {
        assert!(ensure_direct_executable(Path::new(r"C:\Windows\System32\cmd.exe")).is_err());
        assert!(ensure_direct_executable(Path::new(r"C:\Games\launch.bat")).is_err());
        assert!(ensure_direct_executable(Path::new(r"C:\Games\game.exe")).is_ok());
    }

    #[test]
    fn dolphin_keeps_rom_and_adds_graphics_and_pad() {
        let mut options = EmulatorOptions::default();
        options.fullscreen = true;
        options.scale = Some(2);
        options.renderer = Some("Vulkan".into());
        let rom = r"D:\Jogos\Final Fantasy.iso";
        let plan = assemble(r#"-b -e "{rom}""#, &emulator("dolphin", "", options), rom, Some(1)).unwrap();
        assert_eq!(plan.args.iter().filter(|arg| arg.as_str() == rom).count(), 1);
        assert!(plan.args.windows(2).any(|pair| {
            pair[0] == "-C" && pair[1] == "Graphics.Settings.InternalResolution=2"
        }));
        assert!(plan.args.windows(2).any(|pair| pair[0] == "-C" && pair[1] == "Dolphin.Display.Fullscreen=True"));
        assert!(plan.args.windows(2).any(|pair| pair[0] == "-C" && pair[1] == "Dolphin.Core.GFXBackend=Vulkan"));
        assert!(plan.args.windows(2).any(|pair| pair[0] == "-C" && pair[1] == "GCPad.GCPad1.Device=XInput/1/Gamepad"));
        assert!(plan.config.is_none());
    }

    #[test]
    fn skips_fullscreen_already_in_the_template() {
        let mut options = EmulatorOptions::default();
        options.fullscreen = true;
        let plan = assemble(r#"-fullscreen "{rom}""#, &emulator("pcsx2", "", options), "jogo.iso", Some(0)).unwrap();
        assert_eq!(plan.args.iter().filter(|arg| arg.as_str() == "-fullscreen").count(), 1);
        assert_eq!(plan.args.last().map(String::as_str), Some("jogo.iso"));
        assert!(plan.config.is_none());
    }

    #[test]
    fn builtin_controller_does_not_add_arguments() {
        let options = EmulatorOptions::default();
        let plan = assemble(r#"-batch "{rom}""#, &emulator("pcsx2", "", options), "jogo.iso", Some(0)).unwrap();
        assert_eq!(plan.args, vec!["-batch".to_string(), "jogo.iso".to_string()]);
    }

    #[test]
    fn controller_off_skips_the_pad() {
        let mut options = EmulatorOptions::default();
        options.use_controller = false;
        let plan = assemble(r#"-b -e "{rom}""#, &emulator("dolphin", "", options), "jogo.iso", Some(0)).unwrap();
        assert!(!plan.args.iter().any(|arg| arg.contains("XInput")));
    }

    #[test]
    fn retroarch_writes_pad_only_when_connected() {
        let mut options = EmulatorOptions::default();
        options.core = Some(r"C:\RetroArch\cores\fceumm.dll".into());
        options.renderer = Some("vulkan".into());
        let with_pad = assemble(r#""{rom}""#, &emulator("retroarch", "", options.clone()), "jogo.nes", Some(0)).unwrap();
        assert_eq!(with_pad.args[0], "-L");
        assert_eq!(with_pad.args[1], r"C:\RetroArch\cores\fceumm.dll");
        let config = with_pad.config.unwrap();
        assert!(config.contains("input_player1_joypad_index = \"0\""));
        assert!(config.contains("video_driver = \"vulkan\""));
        assert!(config.contains("video_vsync = \"true\""));

        options.use_controller = true;
        let without_pad = assemble(r#""{rom}""#, &emulator("retroarch", "", options), "jogo.nes", None).unwrap();
        let config = without_pad.config.unwrap();
        assert!(!config.contains("input_joypad_driver"));
        assert!(config.contains("video_vsync = \"true\""));
    }

    #[test]
    fn xenia_vsync_is_one_argument() {
        let mut options = EmulatorOptions::default();
        options.vsync = false;
        options.renderer = Some("d3d12".into());
        let plan = assemble(r#""{rom}""#, &emulator("xenia", "", options), "jogo.iso", None).unwrap();
        assert!(plan.args.iter().any(|arg| arg == "--vsync=false"));
        assert!(plan.args.iter().any(|arg| arg == "--gpu=d3d12"));
        assert_eq!(plan.args.last().map(String::as_str), Some("jogo.iso"));
    }
}
