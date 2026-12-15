use std::path::Path;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::catalog;
use crate::commands::games::{self, timestamp};
use crate::db::{self, Db};
use crate::emuconfig;
use crate::install;
use crate::launch;
use crate::models::{Emulator, EmulatorDraft, EmulatorInput, EmulatorOptions};
use crate::profiles::{self, ProfileInfo};

#[tauri::command]
pub fn list_emulator_profiles() -> Vec<ProfileInfo> {
    profiles::list()
}

#[tauri::command]
pub fn list_emulators(state: State<'_, Db>) -> Result<Vec<Emulator>, String> {
    let conn = db::lock(&state)?;
    db::list_emulators(&conn)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub emulator_id: Option<String>,
    pub ready: bool,
}

#[tauri::command]
pub fn list_emulator_catalog(app: AppHandle, state: State<'_, Db>) -> Result<Vec<CatalogEntry>, String> {
    let conn = db::lock(&state)?;
    let installed = db::list_emulators(&conn)?;
    let data_dir = db::app_dir(&app)?;
    Ok(catalog::specs()
        .iter()
        .filter_map(|spec| {
            let profile = profiles::find(spec.id)?;
            let existing = match_profile(&installed, &data_dir, spec.id);
            Some(CatalogEntry {
                id: spec.id.to_string(),
                name: profile.name.to_string(),
                platform: profile.platform.to_string(),
                emulator_id: existing.map(|item| item.id.clone()),
                ready: existing.is_some_and(|item| Path::new(&item.exe_path).is_file()),
            })
        })
        .collect())
}

#[tauri::command]
pub async fn install_catalog_emulator(app: AppHandle, state: State<'_, Db>, profile_id: String) -> Result<Emulator, String> {
    let profile_id = profile_id.trim().to_string();
    if catalog::find(&profile_id).is_none() {
        return Err("Emulador desconhecido.".into());
    }
    let data_dir = db::app_dir(&app)?;
    let exe = install::fetch(&app, &data_dir, &profile_id).await?;
    let conn = db::lock(&state)?;
    register(&conn, &data_dir, &profile_id, &exe)
}

#[tauri::command]
pub fn create_emulator(state: State<'_, Db>, input: EmulatorInput) -> Result<Emulator, String> {
    let conn = db::lock(&state)?;
    let mut draft = normalize_emulator(input)?;
    prepare_portable(&mut draft)?;
    let id = uuid::Uuid::new_v4().to_string();
    db::insert_emulator(&conn, &id, &draft, &timestamp())?;
    db::emulator(&conn, &id)
}

#[tauri::command]
pub fn update_emulator(state: State<'_, Db>, id: String, input: EmulatorInput) -> Result<Emulator, String> {
    let conn = db::lock(&state)?;
    let mut draft = normalize_emulator(input)?;
    prepare_portable(&mut draft)?;
    db::update_emulator(&conn, &id, &draft)?;
    db::emulator(&conn, &id)
}

#[tauri::command]
pub fn delete_emulator(app: AppHandle, state: State<'_, Db>, id: String) -> Result<(), String> {
    let conn = db::lock(&state)?;
    if db::games_using_emulator(&conn, &id)? > 0 {
        return Err("Ainda há jogos usando este emulador.".into());
    }
    let emulator = db::emulator(&conn, &id)?;
    let data_dir = db::app_dir(&app)?;
    install::remove_managed(&data_dir, &emulator.profile_id, Path::new(&emulator.exe_path))?;
    db::delete_emulator(&conn, &id)
}

fn normalize_emulator(input: EmulatorInput) -> Result<EmulatorDraft, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Dê um nome ao emulador.".into());
    }
    let exe_path = games::required_existing_file(Some(input.exe_path), "Escolha o executável do emulador.", "O emulador")?;
    let arguments_template = launch::normalize_template(&input.arguments_template)?;
    let working_dir = games::clean_dir(input.working_dir)?;
    let profile_id = input.profile_id.trim().to_string();
    let profile = if profile_id.is_empty() {
        None
    } else {
        Some(profiles::find(&profile_id).ok_or("Emulador desconhecido.")?)
    };

    let mut options = input.options;
    options.renderer = blank(options.renderer);
    options.aspect = blank(options.aspect);
    options.texture_filter = blank(options.texture_filter);
    options.audio_backend = blank(options.audio_backend);
    options.bios_path = blank(options.bios_path);
    options.crop = blank(options.crop);
    options.display_scale = blank(options.display_scale);
    options.dithering = blank(options.dithering);
    options.anisotropic = blank(options.anisotropic);
    options.deinterlace = blank(options.deinterlace);
    options.audio_sync = blank(options.audio_sync);
    options.interpolation = blank(options.interpolation);
    let portable = profile.and_then(|item| catalog::settings(item.id));
    if let Some(scale) = options.scale {
        if let Some(settings) = portable.filter(|item| !item.scales.is_empty()) {
            if !settings.scales.contains(&scale) {
                return Err("Escala interna desconhecida.".into());
            }
        } else if !(1..=4).contains(&scale) {
            return Err("A escala interna precisa ser de 1x a 4x.".into());
        }
    }
    if let Some(renderer) = options.renderer.as_deref() {
        let from_profile = profile.map(|item| item.renderers).unwrap_or(&[]);
        let from_portable = portable.map(|item| item.renderers).unwrap_or(&[]);
        let allowed = from_profile.iter().any(|choice| choice.id == renderer)
            || from_portable.iter().any(|choice| choice.id == renderer);
        if !allowed {
            return Err("Renderizador desconhecido.".into());
        }
    }
    restrict_portable(portable, &mut options)?;
    options.core = blank(options.core);
    if profile.is_some_and(|item| item.core) {
        if let Some(core) = options.core.as_deref() {
            if !Path::new(core).is_file() {
                return Err("O núcleo do RetroArch não foi encontrado.".into());
            }
        }
    } else {
        options.core = None;
    }

    Ok(EmulatorDraft {
        name: name.to_string(),
        exe_path,
        arguments_template,
        working_dir,
        platform: input.platform.trim().to_string(),
        profile_id,
        options,
    })
}

fn prepare_portable(draft: &mut EmulatorDraft) -> Result<(), String> {
    if catalog::settings(&draft.profile_id).is_none() {
        return Ok(());
    }
    let exe = Path::new(&draft.exe_path);
    draft.options.bios_path = emuconfig::place_bios(exe, draft.options.bios_path.as_deref())?;
    emuconfig::apply(&draft.profile_id, exe, &draft.options)
}

fn register(conn: &rusqlite::Connection, data_dir: &Path, profile_id: &str, exe: &Path) -> Result<Emulator, String> {
    let profile = profiles::find(profile_id).ok_or("Emulador desconhecido.")?;
    let installed = db::list_emulators(conn)?;
    let working_dir = Some(install::parent_dir(exe)?);
    let exe_path = exe.to_string_lossy().into_owned();
    if let Some(existing) = match_profile(&installed, data_dir, profile_id) {
        let id = existing.id.clone();
        let mut draft = EmulatorDraft {
            name: existing.name.clone(),
            exe_path,
            arguments_template: existing.arguments_template.clone(),
            working_dir,
            platform: existing.platform.clone(),
            profile_id: profile_id.to_string(),
            options: existing.options.clone(),
        };
        prepare_portable(&mut draft)?;
        db::update_emulator(conn, &id, &draft)?;
        return db::emulator(conn, &id);
    }
    let mut draft = EmulatorDraft {
        name: profile.name.to_string(),
        exe_path,
        arguments_template: profile.template.to_string(),
        working_dir,
        platform: profile.platform.to_string(),
        profile_id: profile_id.to_string(),
        options: EmulatorOptions::default(),
    };
    prepare_portable(&mut draft)?;
    let id = uuid::Uuid::new_v4().to_string();
    db::insert_emulator(conn, &id, &draft, &timestamp())?;
    db::emulator(conn, &id)
}

fn match_profile<'a>(installed: &'a [Emulator], data_dir: &Path, profile_id: &str) -> Option<&'a Emulator> {
    installed
        .iter()
        .find(|item| item.profile_id == profile_id && install::exe_is_managed(data_dir, profile_id, Path::new(&item.exe_path)))
        .or_else(|| installed.iter().find(|item| item.profile_id == profile_id))
}

fn restrict_portable(portable: Option<&catalog::Settings>, options: &mut EmulatorOptions) -> Result<(), String> {
    let Some(settings) = portable else {
        options.aspect = None;
        options.texture_filter = None;
        options.volume = None;
        options.audio_backend = None;
        options.audio_rate = None;
        options.audio_buffer = None;
        options.bios_path = None;
        options.crop = None;
        options.display_scale = None;
        options.dithering = None;
        options.pgxp = None;
        options.anisotropic = None;
        options.deinterlace = None;
        options.audio_sync = None;
        options.integer_scale = None;
        options.interpolation = None;
        options.mute = None;
        return Ok(());
    };
    options.aspect = known(options.aspect.take(), settings.aspects, "Proporção desconhecida.")?;
    options.texture_filter = known(options.texture_filter.take(), settings.filters, "Filtro desconhecido.")?;
    options.crop = known(options.crop.take(), settings.crops, "Corte desconhecido.")?;
    options.display_scale = known(options.display_scale.take(), settings.display_scales, "Escala da imagem desconhecida.")?;
    options.dithering = known(options.dithering.take(), settings.dithering, "Cor desconhecida.")?;
    options.anisotropic = known(options.anisotropic.take(), settings.anisotropic, "Filtro anisotrópico desconhecido.")?;
    options.deinterlace = known(options.deinterlace.take(), settings.deinterlace, "Desentrelaçamento desconhecido.")?;
    options.audio_backend = known(options.audio_backend.take(), settings.audio_backends, "Saída de áudio desconhecida.")?;
    options.audio_sync = known(options.audio_sync.take(), settings.audio_sync, "Sincronia de áudio desconhecida.")?;
    options.interpolation = known(options.interpolation.take(), settings.interpolation, "Interpolação desconhecida.")?;
    if !settings.pgxp {
        options.pgxp = None;
    }
    if !settings.integer_scale {
        options.integer_scale = None;
    }
    if !settings.mute {
        options.mute = None;
    }
    if !settings.volume {
        options.volume = None;
    } else if options.volume.is_some_and(|volume| volume > 100) {
        return Err("O volume precisa ficar entre 0 e 100.".into());
    }
    if settings.audio_rates.is_empty() {
        options.audio_rate = None;
    } else if options.audio_rate.is_some_and(|rate| !settings.audio_rates.contains(&rate)) {
        return Err("Taxa de áudio desconhecida.".into());
    }
    if settings.audio_buffers.is_empty() {
        options.audio_buffer = None;
    } else if options.audio_buffer.is_some_and(|buffer| !settings.audio_buffers.contains(&buffer)) {
        return Err("Buffer de áudio desconhecido.".into());
    }
    if !settings.bios {
        options.bios_path = None;
    }
    Ok(())
}

fn known(value: Option<String>, choices: &[catalog::Choice], message: &str) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    if choices.is_empty() {
        return Ok(None);
    }
    if choices.iter().any(|choice| choice.id == value) {
        Ok(Some(value))
    } else {
        Err(message.into())
    }
}

fn blank(value: Option<String>) -> Option<String> {
    value.map(|item| item.trim().to_string()).filter(|item| !item.is_empty())
}
