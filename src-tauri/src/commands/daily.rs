use std::collections::HashSet;

use tauri::State;

use crate::commands::GenerationRegistry;
use crate::commands::error::IpcErrorDto;
use crate::commands::warmer::{PuzzleWarmCoordinator, daily_cache_key};
use crate::domain::cancellation::CancellationToken;
use crate::domain::classic_rating::RATED_CLASSIC_GENERATOR_VERSION;
use crate::domain::daily_seed::{generate_daily_classic_for_version, validate_daily_date};
use crate::domain::sudoku::CELL_COUNT;
use crate::storage::{ActiveGameSnapshot, DailySummaryDto, GameStore, SNAPSHOT_SCHEMA_VERSION};

pub(crate) fn build_daily_snapshot(
    date_iso: &str,
    cancellation: &CancellationToken,
) -> Result<ActiveGameSnapshot, IpcErrorDto> {
    let generated =
        generate_daily_classic_for_version(date_iso, RATED_CLASSIC_GENERATOR_VERSION, cancellation)
            .map_err(IpcErrorDto::from)?;
    let puzzle_cells = generated.puzzle.puzzle.cells().to_vec();
    Ok(ActiveGameSnapshot {
        schema_version: SNAPSHOT_SCHEMA_VERSION,
        mode: "daily".to_owned(),
        puzzle_id: format!("daily-{date_iso}"),
        seed: generated.puzzle.seed.to_string(),
        generator_version: generated.puzzle.generator_version,
        fingerprint: generated.puzzle.fingerprint.to_string(),
        difficulty: generated.rating.difficulty.as_str().to_owned(),
        difficulty_rating: generated.rating.score,
        highest_technique: generated.rating.highest_technique.as_str().to_owned(),
        daily_date: Some(date_iso.to_owned()),
        time_limit_seconds: None,
        remaining_seconds: None,
        timed_out: false,
        killer_cages: Vec::new(),
        content_id: None,
        content_item_id: None,
        content_level: None,
        puzzle: puzzle_cells.clone(),
        solution: generated.puzzle.solution.cells().to_vec(),
        entries: puzzle_cells,
        notes: vec![Vec::new(); CELL_COUNT],
        elapsed_seconds: 0,
        hints_used: 0,
        mistakes: Some(0),
        completed: false,
        abandoned: false,
        undo_stack: Vec::new(),
        redo_stack: Vec::new(),
    })
}

#[tauri::command]
pub async fn open_daily_challenge(
    date_iso: String,
    today_iso: String,
    request_id: String,
    registry: State<'_, GenerationRegistry>,
    store: State<'_, GameStore>,
    warmer: State<'_, PuzzleWarmCoordinator>,
) -> Result<ActiveGameSnapshot, IpcErrorDto> {
    let _foreground = warmer.begin_foreground();
    validate_daily_date(&date_iso, &today_iso).map_err(IpcErrorDto::from)?;

    if let Some(existing) = store
        .load_daily_snapshot(&date_iso)
        .map_err(IpcErrorDto::from)?
    {
        store
            .save_active_game(&existing)
            .map_err(IpcErrorDto::from)?;
        return Ok(existing);
    }

    if let Some(payload) = store
        .pop_pregenerated_puzzle(
            &daily_cache_key(&date_iso),
            RATED_CLASSIC_GENERATOR_VERSION,
            &HashSet::new(),
        )
        .map_err(IpcErrorDto::from)?
        && let Ok(snapshot) = serde_json::from_str::<ActiveGameSnapshot>(&payload)
    {
        store
            .save_active_game(&snapshot)
            .map_err(IpcErrorDto::from)?;
        return Ok(snapshot);
    }

    let cancellation = registry.begin(&request_id).map_err(IpcErrorDto::from)?;
    let date_clone = date_iso.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        build_daily_snapshot(&date_clone, &cancellation)
    })
    .await;
    registry.finish(&request_id).map_err(IpcErrorDto::from)?;

    let snapshot =
        result.map_err(|error| IpcErrorDto::internal("open_daily_challenge", error))??;
    store
        .save_active_game(&snapshot)
        .map_err(IpcErrorDto::from)?;
    Ok(snapshot)
}

#[tauri::command]
pub fn load_daily_summary(
    today_iso: String,
    store: State<'_, GameStore>,
) -> Result<DailySummaryDto, IpcErrorDto> {
    store
        .load_daily_summary(&today_iso)
        .map_err(IpcErrorDto::from)
}
