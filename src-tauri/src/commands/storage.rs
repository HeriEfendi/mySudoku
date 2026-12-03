use tauri::State;

use crate::commands::error::IpcErrorDto;
use crate::storage::{ActiveGameSnapshot, ClassicDifficultyStatDto, GameStore};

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

#[tauri::command]
pub fn get_theme_preference(store: State<'_, GameStore>) -> Result<String, IpcErrorDto> {
    store.get_theme_preference().map_err(IpcErrorDto::from)
}

#[tauri::command]
pub fn set_theme_preference(theme: String, store: State<'_, GameStore>) -> Result<(), IpcErrorDto> {
    store
        .set_theme_preference(&theme)
        .map_err(IpcErrorDto::from)
}

#[tauri::command]
pub fn record_classic_completion(
    difficulty: String,
    elapsed_seconds: u32,
    hints_used: u16,
    store: State<'_, GameStore>,
) -> Result<(), IpcErrorDto> {
    store
        .record_classic_completion(&difficulty, elapsed_seconds, hints_used)
        .map_err(IpcErrorDto::from)
}

#[tauri::command]
pub fn load_classic_stats(
    store: State<'_, GameStore>,
) -> Result<Vec<ClassicDifficultyStatDto>, IpcErrorDto> {
    store.load_classic_stats().map_err(IpcErrorDto::from)
}
