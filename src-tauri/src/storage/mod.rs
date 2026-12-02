use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};

use crate::domain::sudoku::{CELL_COUNT, Grid, count_solutions};

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;
const DATABASE_SCHEMA_VERSION: i64 = 1;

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
    pub puzzle: Vec<u8>,
    pub solution: Vec<u8>,
    pub entries: Vec<u8>,
    pub notes: Vec<Vec<u8>>,
    pub elapsed_seconds: u32,
    pub hints_used: u16,
}

#[derive(Debug)]
pub enum StoreError {
    Sql(rusqlite::Error),
    Serialization(serde_json::Error),
    UnsupportedSchemaVersion(i64),
    InvalidSnapshot(&'static str),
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
            puzzle: generated.puzzle.cells().to_vec(),
            solution: generated.solution.cells().to_vec(),
            entries: generated.puzzle.cells().to_vec(),
            notes: vec![Vec::new(); CELL_COUNT],
            elapsed_seconds: 31,
            hints_used: 0,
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
    fn refuses_snapshots_with_invalid_grid_shapes_or_modes() {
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
        ActiveGameSnapshot::export(&ts_rs::Config::default())
            .expect("TypeScript snapshot export should succeed");
    }
}
