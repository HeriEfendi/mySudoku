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
            app.manage(commands::GenerationRegistry::default());
            app.manage(commands::warmer::PuzzleWarmCoordinator::default());
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            app.manage(storage::GameStore::open(
                app_data_dir.join("my_sudoku.sqlite"),
            )?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::classic::generate_classic_unique_puzzle,
            commands::classic::generate_classic_rated_puzzle,
            commands::classic::start_classic_game,
            commands::classic::start_variant_game,
            commands::classic::evaluate_classic_board,
            commands::classic::evaluate_variant_board,
            commands::classic::request_classic_hint,
            commands::classic::request_variant_hint,
            commands::classic::create_random_seed,
            commands::daily::open_daily_challenge,
            commands::daily::load_daily_summary,
            commands::killer::generate_killer_unique_puzzle,
            commands::killer::generate_killer_rated_puzzle,
            commands::killer::start_killer_game,
            commands::warmer::warm_puzzle_caches,
            commands::warmer::warm_seeded_classic_puzzles,
            commands::cancel_generation,
            commands::storage::save_active_game,
            commands::storage::load_active_game,
            commands::storage::delete_active_game,
            commands::storage::get_theme_preference,
            commands::storage::set_theme_preference,
            commands::storage::record_game_result,
            commands::storage::load_game_stats,
            commands::storage::load_content_progress,
            commands::storage::save_content_progress
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
