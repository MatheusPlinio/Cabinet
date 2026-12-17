mod archive;
mod catalog;
mod commands;
mod covers;
mod db;
mod emuconfig;
mod iniutil;
mod install;
mod launch;
mod models;
mod pad;
mod profiles;
mod scan;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let database = db::open(app.handle()).map_err(|message| {
                Box::new(std::io::Error::other(message)) as Box<dyn std::error::Error>
            })?;
            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::games::list_games,
            commands::games::create_game,
            commands::games::update_game,
            commands::games::delete_game,
            commands::games::import_roms,
            commands::games::fetch_covers,
            commands::emulators::list_emulator_profiles,
            commands::emulators::list_emulators,
            commands::emulators::create_emulator,
            commands::emulators::update_emulator,
            commands::emulators::delete_emulator,
            commands::emulators::list_emulator_catalog,
            commands::emulators::install_catalog_emulator,
            commands::dialog::pick_path,
            commands::play::launch_game,
            commands::play::launch_emulator,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir o launcher");
}
