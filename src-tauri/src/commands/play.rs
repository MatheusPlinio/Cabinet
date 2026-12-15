use tauri::{AppHandle, Manager, State};

use crate::commands::games::timestamp;
use crate::db::{self, Db};
use crate::launch;

#[tauri::command]
pub fn launch_game(app: AppHandle, state: State<'_, Db>, id: String) -> Result<(), String> {
    let conn = db::lock(&state)?;
    let game = db::game(&conn, &id)?;
    let emulator = match game.emulator_id.as_deref() {
        Some(emulator_id) if game.kind == "emulated" => Some(db::emulator(&conn, emulator_id)?),
        _ => None,
    };
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|_| "Não foi possível abrir a pasta de dados.".to_string())?;
    launch::start(&game, emulator.as_ref(), &data_dir)?;
    db::mark_played(&conn, &id, &timestamp())?;
    Ok(())
}

#[tauri::command]
pub fn launch_emulator(state: State<'_, Db>, id: String) -> Result<(), String> {
    let conn = db::lock(&state)?;
    let emulator = db::emulator(&conn, &id)?;
    launch::open_emulator(&emulator)
}
