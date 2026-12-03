use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};

use crate::domain::classic_rating::ClassicDifficulty;
use crate::domain::sudoku::{CELL_COUNT, Grid, count_solutions};

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 2;
pub const FINGERPRINT_RETENTION_LIMIT: usize = 1_000;
const DATABASE_SCHEMA_VERSION: i64 = 2;
const THEME_PREFERENCE_KEY: &str = "theme";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/classic/api/"
    )
)]
pub struct GameMoveSnapshot {
    pub cell_index: u8,
    pub previous_entry: u8,
    pub next_entry: u8,
    pub previous_notes: Vec<u8>,
    pub next_notes: Vec<u8>,
    pub is_hint: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/classic/api/"
    )
)]
pub struct ActiveGameSnapshot {
    pub schema_version: u32,
    pub mode: String,
    pub puzzle_id: String,
    pub seed: String,
    pub generator_version: u16,
    pub fingerprint: String,
    pub difficulty: String,
    pub difficulty_rating: u32,
    pub highest_technique: String,
    pub daily_date: Option<String>,
    pub puzzle: Vec<u8>,
    pub solution: Vec<u8>,
    pub entries: Vec<u8>,
    pub notes: Vec<Vec<u8>>,
    pub elapsed_seconds: u32,
    pub hints_used: u16,
    pub completed: bool,
    pub undo_stack: Vec<GameMoveSnapshot>,
    pub redo_stack: Vec<GameMoveSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/classic/api/"
    )
)]
pub struct ClassicDifficultyStatDto {
    pub difficulty: String,
    pub completed_count: u32,
    pub best_time_seconds: Option<u32>,
    pub total_time_seconds: u32,
    pub total_hints_used: u32,
}

#[derive(Debug)]
pub enum StoreError {
    Sql(rusqlite::Error),
    Serialization(serde_json::Error),
    UnsupportedSchemaVersion(i64),
    InvalidSnapshot(&'static str),
    InvalidInput(&'static str),
    PoisonedLock,
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sql(error) => write!(formatter, "SQLite operation failed: {error}"),
            Self::Serialization(error) => {
                write!(formatter, "Snapshot serialization failed: {error}")
            }
            Self::UnsupportedSchemaVersion(version) => {
                write!(formatter, "Unsupported database schema version: {version}")
            }
            Self::InvalidSnapshot(reason) => write!(formatter, "Invalid game snapshot: {reason}"),
            Self::InvalidInput(reason) => write!(formatter, "Invalid storage input: {reason}"),
            Self::PoisonedLock => write!(formatter, "SQLite repository lock is unavailable"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error)
    }
}

pub struct GameStore {
    connection: Mutex<Connection>,
}

impl GameStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, StoreError> {
        let current_version: i64 =
            connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

        if current_version > DATABASE_SCHEMA_VERSION {
            return Err(StoreError::UnsupportedSchemaVersion(current_version));
        }

        if current_version < DATABASE_SCHEMA_VERSION {
            let transaction = connection.transaction()?;
            apply_migrations(&transaction, current_version)?;
            transaction.commit()?;
        }

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn save_active_game(&self, snapshot: &ActiveGameSnapshot) -> Result<(), StoreError> {
        validate_snapshot(snapshot)?;
        let payload = serde_json::to_string(snapshot)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        connection.execute(
            "INSERT INTO active_games (mode, payload_json, updated_at)
             VALUES (?1, ?2, CURRENT_TIMESTAMP)
             ON CONFLICT(mode) DO UPDATE SET
               payload_json = excluded.payload_json,
               updated_at = CURRENT_TIMESTAMP",
            (&snapshot.mode, payload),
        )?;
        Ok(())
    }

    pub fn load_active_game(&self, mode: &str) -> Result<Option<ActiveGameSnapshot>, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let payload = connection
            .query_row(
                "SELECT payload_json FROM active_games WHERE mode = ?1",
                [mode],
                |row| row.get::<_, String>(0),
            )
            .optional()?;

        let Some(payload) = payload else {
            return Ok(None);
        };
        let snapshot: ActiveGameSnapshot = serde_json::from_str(&payload)?;
        validate_snapshot(&snapshot)?;
        Ok(Some(snapshot))
    }

    pub fn delete_active_game(&self, mode: &str) -> Result<(), StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        connection.execute("DELETE FROM active_games WHERE mode = ?1", [mode])?;
        Ok(())
    }

    pub fn recent_fingerprints(
        &self,
        mode: &str,
        difficulty: &str,
        limit: usize,
    ) -> Result<HashSet<u64>, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let mut statement = connection.prepare(
            "SELECT fingerprint FROM recent_fingerprints
             WHERE mode = ?1 AND difficulty = ?2
             ORDER BY id DESC
             LIMIT ?3",
        )?;
        let rows = statement.query_map((mode, difficulty, limit as i64), |row| {
            row.get::<_, String>(0)
        })?;
        let mut fingerprints = HashSet::new();
        for row in rows {
            if let Ok(parsed) = row?.parse::<u64>() {
                fingerprints.insert(parsed);
            }
        }
        Ok(fingerprints)
    }

    pub fn record_fingerprint(
        &self,
        mode: &str,
        difficulty: &str,
        fingerprint: u64,
        retention_limit: usize,
    ) -> Result<(), StoreError> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO recent_fingerprints (mode, difficulty, fingerprint)
             VALUES (?1, ?2, ?3)",
            (mode, difficulty, fingerprint.to_string()),
        )?;
        if retention_limit > 0 {
            transaction.execute(
                "DELETE FROM recent_fingerprints
                 WHERE mode = ?1 AND difficulty = ?2
                   AND id NOT IN (
                     SELECT id FROM recent_fingerprints
                     WHERE mode = ?1 AND difficulty = ?2
                     ORDER BY id DESC
                     LIMIT ?3
                   )",
                (mode, difficulty, retention_limit as i64),
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn get_theme_preference(&self) -> Result<String, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let stored = connection
            .query_row(
                "SELECT value FROM preferences WHERE key = ?1",
                [THEME_PREFERENCE_KEY],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        match stored.as_deref() {
            None => Ok("system".to_owned()),
            Some(theme @ ("light" | "dark" | "system")) => Ok(theme.to_owned()),
            Some(_) => Err(StoreError::InvalidInput("preferensi tema tidak valid")),
        }
    }

    pub fn set_theme_preference(&self, theme: &str) -> Result<(), StoreError> {
        if !matches!(theme, "light" | "dark" | "system") {
            return Err(StoreError::InvalidInput(
                "tema harus bernilai light, dark, atau system",
            ));
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        connection.execute(
            "INSERT INTO preferences (key, value, updated_at)
             VALUES (?1, ?2, CURRENT_TIMESTAMP)
             ON CONFLICT(key) DO UPDATE SET
               value = excluded.value,
               updated_at = CURRENT_TIMESTAMP",
            (THEME_PREFERENCE_KEY, theme),
        )?;
        Ok(())
    }

    pub fn record_classic_completion(
        &self,
        difficulty: &str,
        elapsed_seconds: u32,
        hints_used: u16,
    ) -> Result<(), StoreError> {
        if difficulty.parse::<ClassicDifficulty>().is_err() {
            return Err(StoreError::InvalidInput("tingkat Classic tidak dikenal"));
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        connection.execute(
            "INSERT INTO game_stats (
                mode, difficulty, completed_count, best_time_seconds,
                total_time_seconds, total_hints_used, updated_at
             )
             VALUES ('classic', ?1, 1, ?2, ?2, ?3, CURRENT_TIMESTAMP)
             ON CONFLICT(mode, difficulty) DO UPDATE SET
               completed_count = game_stats.completed_count + 1,
               best_time_seconds = CASE
                 WHEN game_stats.best_time_seconds IS NULL
                   OR excluded.best_time_seconds < game_stats.best_time_seconds
                 THEN excluded.best_time_seconds
                 ELSE game_stats.best_time_seconds
               END,
               total_time_seconds = game_stats.total_time_seconds + excluded.total_time_seconds,
               total_hints_used = game_stats.total_hints_used + excluded.total_hints_used,
               updated_at = CURRENT_TIMESTAMP",
            (
                difficulty,
                i64::from(elapsed_seconds),
                i64::from(hints_used),
            ),
        )?;
        Ok(())
    }

    pub fn load_classic_stats(&self) -> Result<Vec<ClassicDifficultyStatDto>, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let mut statement = connection.prepare(
            "SELECT difficulty, completed_count, best_time_seconds, total_time_seconds, total_hints_used
             FROM game_stats
             WHERE mode = 'classic'",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(ClassicDifficultyStatDto {
                difficulty: row.get(0)?,
                completed_count: row.get::<_, u32>(1)?,
                best_time_seconds: row.get::<_, Option<u32>>(2)?,
                total_time_seconds: u32::try_from(row.get::<_, i64>(3)?.max(0)).unwrap_or(u32::MAX),
                total_hints_used: u32::try_from(row.get::<_, i64>(4)?.max(0)).unwrap_or(u32::MAX),
            })
        })?;
        let mut stats = Vec::new();
        for row in rows {
            stats.push(row?);
        }
        Ok(stats)
    }

    #[cfg(test)]
    fn in_memory() -> Result<Self, StoreError> {
        Self::from_connection(Connection::open_in_memory()?)
    }
}

fn apply_migrations(transaction: &Transaction<'_>, current_version: i64) -> Result<(), StoreError> {
    if current_version < 1 {
        transaction.execute_batch(include_str!("migrations/001_initial.sql"))?;
        transaction.pragma_update(None, "user_version", 1)?;
    }
    if current_version < 2 {
        transaction.execute_batch(include_str!("migrations/002_classic_mvp.sql"))?;
        transaction.pragma_update(None, "user_version", 2)?;
    }

    Ok(())
}

fn validate_notes(notes: &[u8]) -> Result<(), StoreError> {
    if notes.iter().any(|&digit| !(1..=9).contains(&digit)) {
        return Err(StoreError::InvalidSnapshot(
            "candidate notes must contain digits from 1 to 9",
        ));
    }
    if notes
        .iter()
        .any(|digit| notes.iter().filter(|&&other| other == *digit).count() > 1)
    {
        return Err(StoreError::InvalidSnapshot(
            "candidate notes must not contain duplicates",
        ));
    }
    Ok(())
}

fn validate_move_history(puzzle: &Grid, moves: &[GameMoveSnapshot]) -> Result<(), StoreError> {
    for item in moves {
        let index = usize::from(item.cell_index);
        if index >= CELL_COUNT {
            return Err(StoreError::InvalidSnapshot(
                "history move references an out-of-range cell",
            ));
        }
        if puzzle.cells()[index] != 0 {
            return Err(StoreError::InvalidSnapshot(
                "history move cannot modify a locked given cell",
            ));
        }
        if item.previous_entry > 9 || item.next_entry > 9 {
            return Err(StoreError::InvalidSnapshot(
                "history move cell value must be between 0 and 9",
            ));
        }
        validate_notes(&item.previous_notes)?;
        validate_notes(&item.next_notes)?;
        if item.next_entry != 0 && !item.next_notes.is_empty() {
            return Err(StoreError::InvalidSnapshot(
                "history move cannot keep notes when setting an answer",
            ));
        }
    }
    Ok(())
}

fn validate_snapshot(snapshot: &ActiveGameSnapshot) -> Result<(), StoreError> {
    if snapshot.schema_version != SNAPSHOT_SCHEMA_VERSION {
        return Err(StoreError::InvalidSnapshot(
            "snapshot schema version is unsupported",
        ));
    }
    if snapshot.mode != "classic" {
        return Err(StoreError::InvalidSnapshot(
            "only Classic is supported in this phase",
        ));
    }
    if snapshot.difficulty.parse::<ClassicDifficulty>().is_err() {
        return Err(StoreError::InvalidSnapshot(
            "snapshot difficulty is not a valid Classic difficulty",
        ));
    }
    if snapshot.puzzle.len() != CELL_COUNT
        || snapshot.solution.len() != CELL_COUNT
        || snapshot.entries.len() != CELL_COUNT
        || snapshot.notes.len() != CELL_COUNT
    {
        return Err(StoreError::InvalidSnapshot(
            "puzzle, solution, entries, and notes must contain 81 cells",
        ));
    }
    if snapshot
        .puzzle
        .iter()
        .chain(&snapshot.solution)
        .chain(&snapshot.entries)
        .any(|&value| value > 9)
    {
        return Err(StoreError::InvalidSnapshot(
            "cell values must be between 0 and 9",
        ));
    }
    let puzzle_cells: [u8; CELL_COUNT] = snapshot
        .puzzle
        .clone()
        .try_into()
        .map_err(|_| StoreError::InvalidSnapshot("puzzle must contain 81 cells"))?;
    let solution_cells: [u8; CELL_COUNT] = snapshot
        .solution
        .clone()
        .try_into()
        .map_err(|_| StoreError::InvalidSnapshot("solution must contain 81 cells"))?;
    let puzzle = Grid::from_cells(puzzle_cells)
        .map_err(|_| StoreError::InvalidSnapshot("puzzle violates Sudoku constraints"))?;
    let solution = Grid::from_cells(solution_cells)
        .map_err(|_| StoreError::InvalidSnapshot("solution violates Sudoku constraints"))?;

    if !solution.is_complete_solution() {
        return Err(StoreError::InvalidSnapshot("solution must fill all cells"));
    }
    if puzzle
        .cells()
        .iter()
        .zip(solution.cells())
        .any(|(&given, &answer)| given != 0 && given != answer)
    {
        return Err(StoreError::InvalidSnapshot(
            "given values must agree with the stored solution",
        ));
    }
    if count_solutions(&puzzle, 2) != 1 {
        return Err(StoreError::InvalidSnapshot(
            "puzzle must have exactly one solution",
        ));
    }

    for (index, notes) in snapshot.notes.iter().enumerate() {
        validate_notes(notes)?;
        if !notes.is_empty() && (puzzle.cells()[index] != 0 || snapshot.entries[index] != 0) {
            return Err(StoreError::InvalidSnapshot(
                "candidate notes require an empty editable cell",
            ));
        }
        if puzzle.cells()[index] != 0 && snapshot.entries[index] != puzzle.cells()[index] {
            return Err(StoreError::InvalidSnapshot(
                "given values must remain unchanged in entries",
            ));
        }
    }

    validate_move_history(&puzzle, &snapshot.undo_stack)?;
    validate_move_history(&puzzle, &snapshot.redo_stack)?;

    if snapshot.completed && snapshot.entries != snapshot.solution {
        return Err(StoreError::InvalidSnapshot(
            "completed Classic snapshot must match its solution",
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::sudoku::generate_unique;
    use ts_rs::TS;

    fn valid_snapshot() -> ActiveGameSnapshot {
        let generated = generate_unique(29, 40).expect("test target should be reachable");
        ActiveGameSnapshot {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            mode: "classic".to_owned(),
            puzzle_id: generated.fingerprint.to_string(),
            seed: generated.seed.to_string(),
            generator_version: generated.generator_version,
            fingerprint: generated.fingerprint.to_string(),
            difficulty: "easy".to_owned(),
            difficulty_rating: 410,
            highest_technique: "naked_single".to_owned(),
            daily_date: None,
            puzzle: generated.puzzle.cells().to_vec(),
            solution: generated.solution.cells().to_vec(),
            entries: generated.puzzle.cells().to_vec(),
            notes: vec![Vec::new(); CELL_COUNT],
            elapsed_seconds: 31,
            hints_used: 0,
            completed: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    #[test]
    fn migrates_database_and_round_trips_active_game() {
        let store = GameStore::in_memory().expect("store should initialize");
        let snapshot = valid_snapshot();

        store
            .save_active_game(&snapshot)
            .expect("snapshot should be saved");
        assert_eq!(
            store
                .load_active_game("classic")
                .expect("snapshot should load"),
            Some(snapshot)
        );

        store
            .delete_active_game("classic")
            .expect("snapshot should be deleted");
        assert_eq!(
            store
                .load_active_game("classic")
                .expect("missing record should load as none"),
            None
        );
    }

    #[test]
    fn migrates_from_schema_v1_and_persists_theme_stats_and_fingerprints() {
        let mut connection = Connection::open_in_memory().expect("database should initialize");
        let tx = connection.transaction().expect("tx should start");
        apply_migrations(&tx, 0).expect("v2 migration should succeed");
        tx.commit().expect("tx should commit");

        // Also test upgrading an existing v1 database specifically
        let mut v1_conn = Connection::open_in_memory().expect("db should open");
        let v1_tx = v1_conn.transaction().expect("tx should start");
        v1_tx
            .execute_batch(include_str!("migrations/001_initial.sql"))
            .expect("v1 sql should apply");
        v1_tx
            .pragma_update(None, "user_version", 1)
            .expect("v1 pragma should update");
        v1_tx.commit().expect("v1 commit");

        let store = GameStore::from_connection(v1_conn).expect("upgrade to v2 should succeed");
        assert_eq!(
            store
                .get_theme_preference()
                .expect("default theme should load"),
            "system"
        );
        store
            .set_theme_preference("dark")
            .expect("theme should update");
        assert_eq!(
            store.get_theme_preference().expect("theme should load"),
            "dark"
        );

        for fp in 1_u64..=5 {
            store
                .record_fingerprint("classic", "easy", fp, 3)
                .expect("fingerprint should record");
        }
        let recent = store
            .recent_fingerprints("classic", "easy", 10)
            .expect("recent fingerprints should load");
        assert_eq!(recent, HashSet::from([3, 4, 5]));

        store
            .record_classic_completion("easy", 120, 2)
            .expect("first completion should record");
        store
            .record_classic_completion("easy", 90, 1)
            .expect("second completion should update best time");
        let stats = store.load_classic_stats().expect("stats should load");
        assert_eq!(
            stats,
            vec![ClassicDifficultyStatDto {
                difficulty: "easy".to_owned(),
                completed_count: 2,
                best_time_seconds: Some(90),
                total_time_seconds: 210,
                total_hints_used: 3,
            }]
        );
    }

    #[test]
    fn refuses_snapshots_with_invalid_grid_shapes_or_locked_history_moves() {
        let store = GameStore::in_memory().expect("store should initialize");
        let mut snapshot = valid_snapshot();
        snapshot.entries.pop();
        assert!(matches!(
            store.save_active_game(&snapshot),
            Err(StoreError::InvalidSnapshot(_))
        ));

        let mut snapshot = valid_snapshot();
        snapshot.mode = "killer".to_owned();
        assert!(matches!(
            store.save_active_game(&snapshot),
            Err(StoreError::InvalidSnapshot(_))
        ));

        let mut snapshot = valid_snapshot();
        let given_index = snapshot
            .puzzle
            .iter()
            .position(|&v| v != 0)
            .expect("puzzle must contain at least one given");
        snapshot.undo_stack.push(GameMoveSnapshot {
            cell_index: given_index as u8,
            previous_entry: 0,
            next_entry: 1,
            previous_notes: Vec::new(),
            next_notes: Vec::new(),
            is_hint: false,
        });
        assert!(matches!(
            store.save_active_game(&snapshot),
            Err(StoreError::InvalidSnapshot(_))
        ));
    }

    #[test]
    fn refuses_database_schema_versions_newer_than_the_app() {
        let connection = Connection::open_in_memory().expect("database should initialize");
        connection
            .pragma_update(None, "user_version", DATABASE_SCHEMA_VERSION + 1)
            .expect("schema version should be updated");

        assert!(matches!(
            GameStore::from_connection(connection),
            Err(StoreError::UnsupportedSchemaVersion(version))
                if version == DATABASE_SCHEMA_VERSION + 1
        ));
    }

    #[test]
    fn exports_snapshot_typescript_contract() {
        GameMoveSnapshot::export(&ts_rs::Config::default())
            .expect("TypeScript GameMoveSnapshot export should succeed");
        ActiveGameSnapshot::export(&ts_rs::Config::default())
            .expect("TypeScript snapshot export should succeed");
        ClassicDifficultyStatDto::export(&ts_rs::Config::default())
            .expect("TypeScript stats DTO export should succeed");
    }
}
