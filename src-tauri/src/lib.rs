mod commands;
pub mod domain;
pub mod storage;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            app.manage(storage::GameStore::open(
                app_data_dir.join("my_sudoku.sqlite"),
            )?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::classic::generate_classic_unique_puzzle,
            commands::killer::generate_killer_unique_puzzle,
            commands::storage::save_active_game,
            commands::storage::load_active_game,
            commands::storage::delete_active_game
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
