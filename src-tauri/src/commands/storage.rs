use tauri::State;

use crate::commands::error::IpcErrorDto;
use crate::storage::{ActiveGameSnapshot, GameStore};

#[tauri::command]
pub fn save_active_game(
    snapshot: ActiveGameSnapshot,
    store: State<'_, GameStore>,
) -> Result<(), IpcErrorDto> {
    store.save_active_game(&snapshot).map_err(IpcErrorDto::from)
}

#[tauri::command]
pub fn load_active_game(
    mode: String,
    store: State<'_, GameStore>,
) -> Result<Option<ActiveGameSnapshot>, IpcErrorDto> {
    store.load_active_game(&mode).map_err(IpcErrorDto::from)
}

#[tauri::command]
pub fn delete_active_game(mode: String, store: State<'_, GameStore>) -> Result<(), IpcErrorDto> {
    store.delete_active_game(&mode).map_err(IpcErrorDto::from)
}
