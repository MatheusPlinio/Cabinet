use std::collections::HashSet;
use std::path::Path;

use tauri::{AppHandle, Emitter, State};

use crate::covers;
use crate::db::{self, Db};
use crate::launch;
use crate::models::{Game, GameDraft, GameInput};
use crate::scan;

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CoverProgress {
    emulator_id: String,
    done: u32,
    total: u32,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverFetchResult {
    pub found: u32,
    pub missing: u32,
    pub skipped: u32,
}

pub fn timestamp() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

#[tauri::command]
pub fn list_games(state: State<'_, Db>) -> Result<Vec<Game>, String> {
    let conn = db::lock(&state)?;
    db::list_games(&conn)
}

#[tauri::command]
pub fn create_game(app: AppHandle, state: State<'_, Db>, input: GameInput) -> Result<Game, String> {
    let conn = db::lock(&state)?;
    let draft = normalize_game(&conn, input)?;
    let id = uuid::Uuid::new_v4().to_string();
    let cover_path = db::store_cover(&app, &id, draft.cover_source.as_deref(), None)?;
    let created_at = timestamp();
    if let Err(error) = db::insert_game(&conn, &id, &draft, cover_path.as_deref(), &created_at) {
        if let Some(path) = &cover_path {
            db::discard_cover(&app, path);
        }
        return Err(error);
    }
    db::game(&conn, &id)
}

#[tauri::command]
pub fn update_game(
    app: AppHandle,
    state: State<'_, Db>,
    id: String,
    input: GameInput,
) -> Result<Game, String> {
    let conn = db::lock(&state)?;
    let existing = db::game(&conn, &id)?;
    let draft = normalize_game(&conn, input)?;
    let cover_path = db::store_cover(
        &app,
        &id,
        draft.cover_source.as_deref(),
        existing.cover_path.as_deref(),
    )?;
    db::update_game(&conn, &id, &draft, cover_path.as_deref())?;
    db::game(&conn, &id)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRomsResult {
    pub added: u32,
    pub skipped: u32,
}

#[tauri::command]
pub async fn import_roms(
    state: State<'_, Db>,
    emulator_id: String,
    folder: String,
) -> Result<ImportRomsResult, String> {
    let emulator_id = emulator_id.trim().to_string();
    if emulator_id.is_empty() {
        return Err("Emulador não encontrado.".into());
    }
    let folder = folder.trim().to_string();
    let (profile_id, platform, already) = {
        let conn = db::lock(&state)?;
        let emulator = db::emulator(&conn, &emulator_id)?;
        let already = rom_keys(&conn)?;
        (emulator.profile_id, emulator.platform, already)
    };
    let scan = tauri::async_runtime::spawn_blocking(move || {
        scan::collect(Path::new(&folder), &profile_id, &already)
    })
    .await
    .map_err(|_| "Não foi possível ler a pasta.".to_string())??;

    let mut conn = db::lock(&state)?;
    if !db::emulator_exists(&conn, &emulator_id)? {
        return Err("Emulador não encontrado.".into());
    }
    let current = rom_keys(&conn)?;
    let mut skipped = scan.skipped;
    let mut rows = Vec::new();
    for rom in scan.found {
        let key = scan::path_key(Path::new(&rom.path));
        if current.contains(&key) {
            skipped = skipped.saturating_add(1);
            continue;
        }
        if !Path::new(&rom.path).is_file() {
            continue;
        }
        rows.push((
            uuid::Uuid::new_v4().to_string(),
            GameDraft {
                title: rom.title,
                platform: platform.trim().to_string(),
                kind: "emulated".to_string(),
                exe_path: None,
                rom_path: Some(rom.path),
                emulator_id: Some(emulator_id.clone()),
                arguments: None,
                working_dir: None,
                cover_source: None,
                favorite: false,
            },
        ));
    }
    let created_at = timestamp();
    db::insert_games(&mut conn, &rows, &created_at)?;
    let added = u32::try_from(rows.len()).unwrap_or(u32::MAX);
    Ok(ImportRomsResult { added, skipped })
}

fn rom_keys(conn: &rusqlite::Connection) -> Result<HashSet<String>, String> {
    let mut keys = HashSet::new();
    for game in db::list_games(conn)? {
        if let Some(path) = game.rom_path {
            keys.insert(scan::path_key(Path::new(&path)));
        }
    }
    Ok(keys)
}

#[tauri::command]
pub fn delete_game(app: AppHandle, state: State<'_, Db>, id: String) -> Result<(), String> {
    let conn = db::lock(&state)?;
    let existing = db::game(&conn, &id)?;
    db::delete_game(&conn, &id)?;
    if let Some(path) = existing.cover_path {
        db::discard_cover(&app, &path);
    }
    Ok(())
}

#[tauri::command]
pub async fn fetch_covers(
    app: AppHandle,
    state: State<'_, Db>,
    emulator_id: String,
) -> Result<CoverFetchResult, String> {
    let emulator_id = emulator_id.trim().to_string();
    if emulator_id.is_empty() {
        return Err("Emulador não encontrado.".into());
    }
    let (profile_id, pending, skipped) = {
        let conn = db::lock(&state)?;
        let emulator = db::emulator(&conn, &emulator_id)?;
        let pending = db::games_missing_cover(&conn, &emulator_id)?;
        let skipped = db::count_games_with_cover(&conn, &emulator_id)?;
        (emulator.profile_id, pending, skipped)
    };
    if covers::playlists(&profile_id).is_none() {
        return Err("Este emulador não tem capas no Libretro.".into());
    }

    let client = covers::client()?;
    let total = u32::try_from(pending.len()).unwrap_or(u32::MAX);
    emit_cover_progress(&app, &emulator_id, 0, total);
    let mut found = 0u32;
    let mut missing = 0u32;
    for (index, game) in pending.iter().enumerate() {
        let downloaded = covers::pull(&client, &profile_id, game.rom_path.as_deref(), &game.title).await?;
        let saved = match downloaded {
            Some(file) => store_fetched_cover(&app, &state, &game.id, file.path())?,
            None => false,
        };
        if saved {
            found += 1;
        } else {
            missing += 1;
        }
        let done = u32::try_from(index + 1).unwrap_or(total);
        emit_cover_progress(&app, &emulator_id, done, total);
    }
    Ok(CoverFetchResult { found, missing, skipped })
}

fn store_fetched_cover(app: &AppHandle, state: &State<'_, Db>, game_id: &str, source: &Path) -> Result<bool, String> {
    let source = source.to_str().ok_or("Não foi possível baixar as capas.")?;
    let stored = db::store_cover(app, game_id, Some(source), None)?;
    let Some(path) = stored else {
        return Ok(false);
    };
    let conn = db::lock(state)?;
    match db::set_cover_path(&conn, game_id, &path) {
        Ok(true) => Ok(true),
        Ok(false) => {
            db::discard_cover(app, &path);
            Ok(false)
        }
        Err(error) => {
            db::discard_cover(app, &path);
            Err(error)
        }
    }
}

fn emit_cover_progress(app: &AppHandle, emulator_id: &str, done: u32, total: u32) {
    let _ = app.emit(
        "cover-fetch",
        CoverProgress {
            emulator_id: emulator_id.to_string(),
            done,
            total,
        },
    );
}

fn normalize_game(conn: &rusqlite::Connection, input: GameInput) -> Result<GameDraft, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Dê um nome ao jogo.".into());
    }
    let kind = match input.kind.as_str() {
        "native" => "native",
        "emulated" => "emulated",
        _ => return Err("Tipo de jogo inválido.".into()),
    };
    let platform = input.platform.trim().to_string();
    let working_dir = clean_dir(input.working_dir)?;
    let cover_source = blank_to_none(input.cover_source);

    let (exe_path, rom_path, emulator_id, arguments) = if kind == "native" {
        let exe_path = required_existing_file(input.exe_path, "Escolha o executável.", "O executável")?;
        if let Some(arguments) = blank_to_none(input.arguments) {
            launch::split_args(&arguments)?;
            (Some(exe_path), None, None, Some(arguments))
        } else {
            (Some(exe_path), None, None, None)
        }
    } else {
        let emulator_id = blank_to_none(input.emulator_id).ok_or("Escolha um emulador.")?;
        if !db::emulator_exists(conn, &emulator_id)? {
            return Err("Emulador não encontrado.".into());
        }
        let rom_path = required_existing_file(input.rom_path, "Escolha a ROM ou ISO.", "A ROM")?;
        (None, Some(rom_path), Some(emulator_id), None)
    };

    Ok(GameDraft {
        title: title.to_string(),
        platform,
        kind: kind.to_string(),
        exe_path,
        rom_path,
        emulator_id,
        arguments,
        working_dir,
        cover_source,
        favorite: input.favorite,
    })
}

pub fn clean_dir(value: Option<String>) -> Result<Option<String>, String> {
    let Some(value) = blank_to_none(value) else {
        return Ok(None);
    };
    if Path::new(&value).is_dir() {
        Ok(Some(value))
    } else {
        Err("A pasta de trabalho não foi encontrada.".into())
    }
}

pub fn required_existing_file(value: Option<String>, missing: &str, label: &str) -> Result<String, String> {
    let Some(value) = blank_to_none(value) else {
        return Err(missing.into());
    };
    if Path::new(&value).is_file() {
        Ok(value)
    } else {
        Err(format!("{label} não foi encontrado."))
    }
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
}
