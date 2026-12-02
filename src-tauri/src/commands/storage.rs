use tauri::State;

use crate::storage::{ActiveGameSnapshot, GameStore};

#[tauri::command]
pub fn save_active_game(
    snapshot: ActiveGameSnapshot,
    store: State<'_, GameStore>,
) -> Result<(), String> {
    store
        .save_active_game(&snapshot)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn load_active_game(
    mode: String,
    store: State<'_, GameStore>,
) -> Result<Option<ActiveGameSnapshot>, String> {
    store
        .load_active_game(&mode)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_active_game(mode: String, store: State<'_, GameStore>) -> Result<(), String> {
    store
        .delete_active_game(&mode)
        .map_err(|error| error.to_string())
}
