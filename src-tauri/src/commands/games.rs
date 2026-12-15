use std::path::Path;

use tauri::{AppHandle, State};

use crate::db::{self, Db};
use crate::launch;
use crate::models::{Game, GameDraft, GameInput};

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
