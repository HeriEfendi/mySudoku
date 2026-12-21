use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};

use crate::domain::classic_rating::ClassicDifficulty;
use crate::domain::daily_seed::{
    DAILY_FIRST_RELEASE_DATE, calculate_daily_streak, is_valid_iso_date,
};
use crate::domain::killer::{Cage, count_killer_solutions, validate_cages};
use crate::domain::sudoku::{CELL_COUNT, Grid, SudokuVariant, count_solutions, count_solutions_variant};

pub const SNAPSHOT_SCHEMA_VERSION: u32 = 3;
pub const FINGERPRINT_RETENTION_LIMIT: usize = 1_000;
const DATABASE_SCHEMA_VERSION: i64 = 5;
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
    pub time_limit_seconds: Option<u32>,
    pub remaining_seconds: Option<u32>,
    pub timed_out: bool,
    #[serde(default)]
    pub killer_cages: Vec<KillerCageSnapshot>,
    #[serde(default)]
    pub content_id: Option<String>,
    #[serde(default)]
    pub content_item_id: Option<String>,
    #[serde(default)]
    pub content_level: Option<u16>,
    pub puzzle: Vec<u8>,
    pub solution: Vec<u8>,
    pub entries: Vec<u8>,
    pub notes: Vec<Vec<u8>>,
    pub elapsed_seconds: u32,
    pub hints_used: u16,
    #[serde(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mistakes: Option<u8>,
    pub completed: bool,
    #[serde(default)]
    pub abandoned: bool,
    pub undo_stack: Vec<GameMoveSnapshot>,
    pub redo_stack: Vec<GameMoveSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
#[cfg_attr(test, ts(export, export_to = "../../src/features/classic/api/"))]
pub struct KillerCageSnapshot {
    pub target_sum: u16,
    pub cells: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/stats/api/"
    )
)]
pub struct GameModeStatDto {
    pub mode: String,
    pub difficulty: String,
    pub completed_count: u32,
    pub timed_out_count: u32,
    pub best_time_seconds: Option<u32>,
    pub total_time_seconds: u32,
    pub total_hints_used: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/daily/api/"
    )
)]
pub struct DailyArchiveEntryDto {
    pub date_iso: String,
    pub difficulty: String,
    pub generator_version: u16,
    pub completed: bool,
    pub in_progress: bool,
    pub elapsed_seconds: u32,
    pub hints_used: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    test,
    ts(
        export,
        rename_all = "camelCase",
        export_to = "../../src/features/daily/api/"
    )
)]
pub struct DailySummaryDto {
    pub first_release_date: String,
    pub current_streak: u32,
    pub best_streak: u32,
    pub total_completed: u32,
    pub entries: Vec<DailyArchiveEntryDto>,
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
        connection.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )?;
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
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO active_games (mode, payload_json, updated_at)
             VALUES (?1, ?2, CURRENT_TIMESTAMP)
             ON CONFLICT(mode) DO UPDATE SET
               payload_json = excluded.payload_json,
               updated_at = CURRENT_TIMESTAMP",
            (&snapshot.mode, &payload),
        )?;

        if snapshot.mode == "daily"
            && let Some(date_iso) = snapshot.daily_date.as_deref()
        {
            upsert_daily_record(&transaction, date_iso, snapshot, &payload)?;
        }

        transaction.commit()?;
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

    pub fn load_daily_snapshot(
        &self,
        date_iso: &str,
    ) -> Result<Option<ActiveGameSnapshot>, StoreError> {
        if !is_valid_iso_date(date_iso) {
            return Err(StoreError::InvalidInput("tanggal Daily tidak valid"));
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let payload = connection
            .query_row(
                "SELECT snapshot_json FROM daily_puzzles WHERE date_iso = ?1",
                [date_iso],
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

    pub fn save_daily_snapshot(&self, snapshot: &ActiveGameSnapshot) -> Result<(), StoreError> {
        if snapshot.mode != "daily" || snapshot.daily_date.is_none() {
            return Err(StoreError::InvalidSnapshot(
                "daily snapshot requires daily mode and date",
            ));
        }
        validate_snapshot(snapshot)?;
        let date_iso = snapshot
            .daily_date
            .as_deref()
            .ok_or(StoreError::InvalidSnapshot("missing daily date"))?;
        let payload = serde_json::to_string(snapshot)?;
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let transaction = connection.transaction()?;
        upsert_daily_record(&transaction, date_iso, snapshot, &payload)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn load_daily_summary(&self, today_iso: &str) -> Result<DailySummaryDto, StoreError> {
        if !is_valid_iso_date(today_iso) {
            return Err(StoreError::InvalidInput(
                "tanggal lokal hari ini tidak valid",
            ));
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let mut statement = connection.prepare(
            "SELECT date_iso, difficulty, generator_version, completed, elapsed_seconds, hints_used
             FROM daily_puzzles
             ORDER BY date_iso DESC",
        )?;
        let rows = statement.query_map([], |row| {
            let completed = row.get::<_, i64>(3)? != 0;
            Ok(DailyArchiveEntryDto {
                date_iso: row.get(0)?,
                difficulty: row.get(1)?,
                generator_version: row.get(2)?,
                completed,
                in_progress: !completed,
                elapsed_seconds: row.get(4)?,
                hints_used: row.get(5)?,
            })
        })?;

        let mut entries = Vec::new();
        let mut completed_dates = HashSet::new();
        for row in rows {
            let entry = row?;
            if entry.completed {
                completed_dates.insert(entry.date_iso.clone());
            }
            entries.push(entry);
        }

        let streak = calculate_daily_streak(&completed_dates, today_iso);
        Ok(DailySummaryDto {
            first_release_date: DAILY_FIRST_RELEASE_DATE.to_owned(),
            current_streak: streak.current_streak,
            best_streak: streak.best_streak,
            total_completed: streak.total_completed,
            entries,
        })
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

    pub fn record_game_result(
        &self,
        mode: &str,
        difficulty: &str,
        solved: bool,
        timed_out: bool,
        elapsed_seconds: u32,
        hints_used: u16,
    ) -> Result<(), StoreError> {
        if !matches!(mode, "classic" | "daily" | "timed" | "killer" | "sudoku-x" | "hyper") {
            return Err(StoreError::InvalidInput("mode permainan tidak dikenal"));
        }
        if difficulty.parse::<ClassicDifficulty>().is_err() {
            return Err(StoreError::InvalidInput("tingkat kesulitan tidak dikenal"));
        }
        let completed_inc = i64::from(u8::from(solved));
        let timed_out_inc = i64::from(u8::from(timed_out));
        let best_time = solved.then_some(i64::from(elapsed_seconds));

        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        connection.execute(
            "INSERT INTO game_stats (
                mode, difficulty, completed_count, timed_out_count, best_time_seconds,
                total_time_seconds, total_hints_used, updated_at
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, CURRENT_TIMESTAMP)
             ON CONFLICT(mode, difficulty) DO UPDATE SET
               completed_count = game_stats.completed_count + excluded.completed_count,
               timed_out_count = game_stats.timed_out_count + excluded.timed_out_count,
               best_time_seconds = CASE
                 WHEN excluded.best_time_seconds IS NULL THEN game_stats.best_time_seconds
                 WHEN game_stats.best_time_seconds IS NULL
                   OR excluded.best_time_seconds < game_stats.best_time_seconds
                 THEN excluded.best_time_seconds
                 ELSE game_stats.best_time_seconds
               END,
               total_time_seconds = game_stats.total_time_seconds + excluded.total_time_seconds,
               total_hints_used = game_stats.total_hints_used + excluded.total_hints_used,
               updated_at = CURRENT_TIMESTAMP",
            (
                mode,
                difficulty,
                completed_inc,
                timed_out_inc,
                best_time,
                i64::from(elapsed_seconds),
                i64::from(hints_used),
            ),
        )?;
        Ok(())
    }

    pub fn load_game_stats(&self) -> Result<Vec<GameModeStatDto>, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let mut statement = connection.prepare(
            "SELECT mode, difficulty, completed_count, timed_out_count,
                    best_time_seconds, total_time_seconds, total_hints_used
             FROM game_stats
             ORDER BY mode ASC, difficulty ASC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(GameModeStatDto {
                mode: row.get(0)?,
                difficulty: row.get(1)?,
                completed_count: row.get::<_, u32>(2)?,
                timed_out_count: row.get::<_, u32>(3)?,
                best_time_seconds: row.get::<_, Option<u32>>(4)?,
                total_time_seconds: u32::try_from(row.get::<_, i64>(5)?.max(0)).unwrap_or(u32::MAX),
                total_hints_used: u32::try_from(row.get::<_, i64>(6)?.max(0)).unwrap_or(u32::MAX),
            })
        })?;
        let mut stats = Vec::new();
        for row in rows {
            stats.push(row?);
        }
        Ok(stats)
    }

    pub fn load_content_progress(&self, content_id: &str) -> Result<Option<String>, StoreError> {
        validate_content_id(content_id)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        Ok(connection
            .query_row(
                "SELECT progress_json FROM content_progress WHERE content_id = ?1",
                [content_id],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn save_content_progress(
        &self,
        content_id: &str,
        progress_json: &str,
    ) -> Result<(), StoreError> {
        validate_content_id(content_id)?;
        if progress_json.len() > 1_000_000
            || serde_json::from_str::<serde_json::Value>(progress_json).is_err()
        {
            return Err(StoreError::InvalidInput(
                "progres konten lokal tidak valid atau terlalu besar",
            ));
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        connection.execute(
            "INSERT INTO content_progress (content_id, progress_json, updated_at)
             VALUES (?1, ?2, CURRENT_TIMESTAMP)
             ON CONFLICT(content_id) DO UPDATE SET
               progress_json = excluded.progress_json,
               updated_at = CURRENT_TIMESTAMP",
            (content_id, progress_json),
        )?;
        Ok(())
    }

    pub fn has_daily_snapshot(&self, date_iso: &str) -> Result<bool, StoreError> {
        if !is_valid_iso_date(date_iso) {
            return Err(StoreError::InvalidInput("tanggal Daily tidak valid"));
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let found = connection
            .query_row(
                "SELECT 1 FROM daily_puzzles WHERE date_iso = ?1 LIMIT 1",
                [date_iso],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        Ok(found)
    }

    pub fn has_pregenerated_puzzle(
        &self,
        cache_key: &str,
        generator_version: u16,
    ) -> Result<bool, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let found = connection
            .query_row(
                "SELECT 1 FROM pregenerated_puzzles
                 WHERE cache_key = ?1 AND generator_version = ?2
                 LIMIT 1",
                (cache_key, generator_version),
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        Ok(found)
    }

    pub fn peek_pregenerated_puzzle(
        &self,
        cache_key: &str,
        generator_version: u16,
    ) -> Result<Option<String>, StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let payload = connection
            .query_row(
                "SELECT payload_json FROM pregenerated_puzzles
                 WHERE cache_key = ?1 AND generator_version = ?2
                 ORDER BY id DESC
                 LIMIT 1",
                (cache_key, generator_version),
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(payload)
    }

    pub fn pop_pregenerated_puzzle(
        &self,
        cache_key: &str,
        generator_version: u16,
        excluded_fingerprints: &HashSet<u64>,
    ) -> Result<Option<String>, StoreError> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM pregenerated_puzzles
             WHERE cache_key = ?1 AND generator_version != ?2",
            (cache_key, generator_version),
        )?;

        let candidates: Vec<(i64, String, String)> = {
            let mut statement = transaction.prepare(
                "SELECT id, fingerprint, payload_json
                 FROM pregenerated_puzzles
                 WHERE cache_key = ?1 AND generator_version = ?2
                 ORDER BY id ASC",
            )?;
            let rows = statement.query_map((cache_key, generator_version), |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        let mut selected: Option<String> = None;
        for (id, fingerprint, payload) in candidates {
            transaction.execute("DELETE FROM pregenerated_puzzles WHERE id = ?1", [id])?;
            let is_excluded = fingerprint
                .parse::<u64>()
                .ok()
                .is_some_and(|fp| excluded_fingerprints.contains(&fp));
            if !is_excluded {
                selected = Some(payload);
                break;
            }
        }

        transaction.commit()?;
        Ok(selected)
    }

    pub fn push_pregenerated_puzzle(
        &self,
        cache_key: &str,
        generator_version: u16,
        fingerprint: &str,
        payload_json: &str,
        max_per_key: usize,
    ) -> Result<(), StoreError> {
        if max_per_key == 0 {
            return Ok(());
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "DELETE FROM pregenerated_puzzles
             WHERE cache_key = ?1 AND generator_version != ?2",
            (cache_key, generator_version),
        )?;
        let existing_count: i64 = transaction.query_row(
            "SELECT COUNT(*) FROM pregenerated_puzzles
             WHERE cache_key = ?1 AND generator_version = ?2",
            (cache_key, generator_version),
            |row| row.get(0),
        )?;
        if existing_count < max_per_key as i64 {
            transaction.execute(
                "INSERT INTO pregenerated_puzzles (cache_key, generator_version, fingerprint, payload_json)
                 VALUES (?1, ?2, ?3, ?4)",
                (cache_key, generator_version, fingerprint, payload_json),
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn trim_pregenerated_prefix(
        &self,
        prefix: &str,
        keep_limit: usize,
    ) -> Result<(), StoreError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| StoreError::PoisonedLock)?;
        let pattern = format!("{prefix}%");
        connection.execute(
            "DELETE FROM pregenerated_puzzles
             WHERE cache_key LIKE ?1
               AND id NOT IN (
                 SELECT id FROM pregenerated_puzzles
                 WHERE cache_key LIKE ?1
                 ORDER BY id DESC
                 LIMIT ?2
               )",
            (&pattern, keep_limit as i64),
        )?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn in_memory() -> Result<Self, StoreError> {
        Self::from_connection(Connection::open_in_memory()?)
    }
}

fn upsert_daily_record(
    transaction: &Transaction<'_>,
    date_iso: &str,
    snapshot: &ActiveGameSnapshot,
    payload: &str,
) -> Result<(), StoreError> {
    let completed = i64::from(u8::from(snapshot.completed));
    transaction.execute(
        "INSERT INTO daily_puzzles (
            date_iso, generator_version, difficulty, snapshot_json,
            completed, completed_at, elapsed_seconds, hints_used, updated_at
         )
         VALUES (
            ?1, ?2, ?3, ?4, ?5,
            CASE WHEN ?5 = 1 THEN CURRENT_TIMESTAMP ELSE NULL END,
            ?6, ?7, CURRENT_TIMESTAMP
         )
         ON CONFLICT(date_iso) DO UPDATE SET
           snapshot_json = excluded.snapshot_json,
           completed = MAX(daily_puzzles.completed, excluded.completed),
           completed_at = COALESCE(
             daily_puzzles.completed_at,
             CASE WHEN excluded.completed = 1 THEN CURRENT_TIMESTAMP ELSE NULL END
           ),
           elapsed_seconds = excluded.elapsed_seconds,
           hints_used = excluded.hints_used,
           updated_at = CURRENT_TIMESTAMP",
        (
            date_iso,
            snapshot.generator_version,
            &snapshot.difficulty,
            payload,
            completed,
            snapshot.elapsed_seconds,
            snapshot.hints_used,
        ),
    )?;
    Ok(())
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
    if current_version < 3 {
        transaction.execute_batch(include_str!("migrations/003_daily_timed.sql"))?;
        transaction.pragma_update(None, "user_version", 3)?;
    }
    if current_version < 4 {
        transaction.execute_batch(include_str!("migrations/004_local_content.sql"))?;
        transaction.pragma_update(None, "user_version", 4)?;
    }
    if current_version < 5 {
        transaction.execute_batch(include_str!("migrations/005_puzzle_cache.sql"))?;
        transaction.pragma_update(None, "user_version", 5)?;
    }

    Ok(())
}

fn validate_content_id(content_id: &str) -> Result<(), StoreError> {
    if content_id.is_empty()
        || content_id.len() > 120
        || !content_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(StoreError::InvalidInput("ID konten lokal tidak valid"));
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
    let mistakes = snapshot.mistakes.unwrap_or(0);
    if mistakes > 3 || (mistakes == 3 && (!snapshot.completed || !snapshot.abandoned)) {
        return Err(StoreError::InvalidSnapshot(
            "three mistakes must end the game as an abandoned result",
        ));
    }
    if !matches!(
        snapshot.mode.as_str(),
        "classic" | "daily" | "timed" | "killer" | "sudoku-x" | "hyper"
    ) {
        return Err(StoreError::InvalidSnapshot(
            "mode is not supported in this phase",
        ));
    }
    if snapshot.mode != "killer" && !snapshot.killer_cages.is_empty() {
        return Err(StoreError::InvalidSnapshot(
            "killer cages are only valid for Killer mode",
        ));
    }
    if snapshot.mode == "daily"
        && !snapshot
            .daily_date
            .as_deref()
            .is_some_and(is_valid_iso_date)
    {
        return Err(StoreError::InvalidSnapshot(
            "daily snapshot requires a valid ISO date",
        ));
    }
    if snapshot.mode == "timed" {
        let Some(limit) = snapshot.time_limit_seconds else {
            return Err(StoreError::InvalidSnapshot(
                "timed snapshot requires timeLimitSeconds",
            ));
        };
        if !matches!(limit, 300 | 600 | 900) {
            return Err(StoreError::InvalidSnapshot(
                "timed limit must be 5, 10, or 15 minutes",
            ));
        }
        let Some(remaining) = snapshot.remaining_seconds else {
            return Err(StoreError::InvalidSnapshot(
                "timed snapshot requires remainingSeconds",
            ));
        };
        if remaining > limit {
            return Err(StoreError::InvalidSnapshot(
                "remainingSeconds cannot exceed timeLimitSeconds",
            ));
        }
        if snapshot.timed_out && (snapshot.completed || remaining != 0) {
            return Err(StoreError::InvalidSnapshot(
                "timed out snapshot must have zero remaining seconds and not be completed",
            ));
        }
    } else if snapshot.timed_out {
        return Err(StoreError::InvalidSnapshot(
            "timedOut is only valid for timed mode",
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
    let variant = match snapshot.mode.as_str() {
        "sudoku-x" => SudokuVariant::X,
        "hyper" => SudokuVariant::Hyper,
        _ => SudokuVariant::Classic,
    };
    let puzzle = Grid::from_cells(puzzle_cells)
        .map_err(|_| StoreError::InvalidSnapshot("puzzle violates Sudoku constraints"))?;
    let solution = Grid::from_cells(solution_cells)
        .map_err(|_| StoreError::InvalidSnapshot("solution violates Sudoku constraints"))?;

    if puzzle.validate_variant(variant).is_err() || solution.validate_variant(variant).is_err() {
        return Err(StoreError::InvalidSnapshot("puzzle violates its variant constraints"));
    }

    if snapshot.mode == "killer" {
        let cages = snapshot
            .killer_cages
            .iter()
            .map(|cage| Cage {
                target_sum: cage.target_sum,
                cells: cage.cells.clone(),
            })
            .collect::<Vec<_>>();
        validate_cages(&solution, &cages)
            .map_err(|_| StoreError::InvalidSnapshot("Killer cages are invalid"))?;
        if count_killer_solutions(&puzzle, &cages, 2)
            .map_err(|_| StoreError::InvalidSnapshot("Killer puzzle could not be validated"))?
            != 1
        {
            return Err(StoreError::InvalidSnapshot(
                "Killer puzzle must have exactly one solution",
            ));
        }
    }
    match (
        &snapshot.content_id,
        &snapshot.content_item_id,
        snapshot.content_level,
    ) {
        (None, None, None) => {}
        (Some(content_id), Some(item_id), Some(level)) if level > 0 => {
            validate_content_id(content_id)?;
            validate_content_id(item_id)?;
        }
        _ => {
            return Err(StoreError::InvalidSnapshot(
                "content progress metadata must be complete",
            ));
        }
    }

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
    let solution_count = if matches!(snapshot.mode.as_str(), "sudoku-x" | "hyper") {
        count_solutions_variant(&puzzle, 2, variant)
    } else {
        count_solutions(&puzzle, 2)
    };
    if snapshot.mode != "killer" && solution_count != 1 {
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

    if snapshot.completed && !snapshot.abandoned && snapshot.entries != snapshot.solution {
        return Err(StoreError::InvalidSnapshot(
            "completed snapshot must match its solution",
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::killer::generate_unique_killer;
    use crate::domain::sudoku::generate_unique;
    use ts_rs::TS;

    fn valid_snapshot(mode: &str) -> ActiveGameSnapshot {
        if mode == "killer" {
            let generated = generate_unique_killer(29).expect("Killer puzzle should generate");
            return ActiveGameSnapshot {
                schema_version: SNAPSHOT_SCHEMA_VERSION,
                mode: mode.to_owned(),
                puzzle_id: generated.fingerprint.to_string(),
                seed: generated.seed.to_string(),
                generator_version: generated.generator_version,
                fingerprint: generated.fingerprint.to_string(),
                difficulty: "easy".to_owned(),
                difficulty_rating: 100,
                highest_technique: "single".to_owned(),
                daily_date: None,
                time_limit_seconds: None,
                remaining_seconds: None,
                timed_out: false,
                killer_cages: generated
                    .cages
                    .into_iter()
                    .map(|cage| KillerCageSnapshot {
                        target_sum: cage.target_sum,
                        cells: cage.cells,
                    })
                    .collect(),
                content_id: None,
                content_item_id: None,
                content_level: None,
                puzzle: generated.puzzle.cells().to_vec(),
                solution: generated.solution.cells().to_vec(),
                entries: generated.puzzle.cells().to_vec(),
                notes: vec![Vec::new(); CELL_COUNT],
                elapsed_seconds: 0,
                hints_used: 0,
                mistakes: Some(0),
                completed: false,
                abandoned: false,
                undo_stack: Vec::new(),
                redo_stack: Vec::new(),
            };
        }
        let generated = generate_unique(29, 40).expect("test target should be reachable");
        ActiveGameSnapshot {
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            mode: mode.to_owned(),
            puzzle_id: generated.fingerprint.to_string(),
            seed: generated.seed.to_string(),
            generator_version: generated.generator_version,
            fingerprint: generated.fingerprint.to_string(),
            difficulty: "easy".to_owned(),
            difficulty_rating: 410,
            highest_technique: "naked_single".to_owned(),
            daily_date: (mode == "daily").then(|| "2026-12-03".to_owned()),
            time_limit_seconds: (mode == "timed").then_some(300),
            remaining_seconds: (mode == "timed").then_some(240),
            timed_out: false,
            killer_cages: Vec::new(),
            content_id: None,
            content_item_id: None,
            content_level: None,
            puzzle: generated.puzzle.cells().to_vec(),
            solution: generated.solution.cells().to_vec(),
            entries: generated.puzzle.cells().to_vec(),
            notes: vec![Vec::new(); CELL_COUNT],
            elapsed_seconds: 31,
            hints_used: 0,
            mistakes: Some(0),
            completed: false,
            abandoned: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    #[test]
    fn migrates_database_and_round_trips_classic_daily_and_timed_snapshots() {
        let store = GameStore::in_memory().expect("store should initialize");
        for mode in ["classic", "daily", "timed", "killer"] {
            let snapshot = valid_snapshot(mode);
            store
                .save_active_game(&snapshot)
                .expect("snapshot should be saved");
            assert_eq!(
                store.load_active_game(mode).expect("snapshot should load"),
                Some(snapshot)
            );
        }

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
    fn persists_daily_archive_without_double_counting_streaks() {
        let store = GameStore::in_memory().expect("store should initialize");
        let mut day1 = valid_snapshot("daily");
        day1.daily_date = Some("2026-12-02".to_owned());
        day1.entries = day1.solution.clone();
        day1.completed = true;
        store
            .save_daily_snapshot(&day1)
            .expect("day1 daily should save");

        // Saving a non-completed replay on day1 must not lose completion
        let mut day1_replay = day1.clone();
        day1_replay.entries = day1_replay.puzzle.clone();
        day1_replay.completed = false;
        store
            .save_daily_snapshot(&day1_replay)
            .expect("day1 replay should save");

        let mut day2 = valid_snapshot("daily");
        day2.daily_date = Some("2026-12-03".to_owned());
        day2.entries = day2.solution.clone();
        day2.completed = true;
        store
            .save_daily_snapshot(&day2)
            .expect("day2 daily should save");

        let summary = store
            .load_daily_summary("2026-12-03")
            .expect("summary should load");
        assert_eq!(summary.current_streak, 2);
        assert_eq!(summary.best_streak, 2);
        assert_eq!(summary.total_completed, 2);
        assert_eq!(summary.entries.len(), 2);
    }

    #[test]
    fn migrates_from_schema_v1_and_persists_theme_stats_and_fingerprints() {
        let mut v1_conn = Connection::open_in_memory().expect("db should open");
        let v1_tx = v1_conn.transaction().expect("tx should start");
        v1_tx
            .execute_batch(include_str!("migrations/001_initial.sql"))
            .expect("v1 sql should apply");
        v1_tx
            .pragma_update(None, "user_version", 1)
            .expect("v1 pragma should update");
        v1_tx.commit().expect("v1 commit");

        let store = GameStore::from_connection(v1_conn).expect("upgrade to v3 should succeed");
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
            .record_game_result("timed", "easy", false, true, 300, 1)
            .expect("timed timeout should record");
        store
            .record_game_result("timed", "easy", true, false, 120, 0)
            .expect("timed win should record");
        let stats = store.load_game_stats().expect("stats should load");
        assert_eq!(
            stats,
            vec![GameModeStatDto {
                mode: "timed".to_owned(),
                difficulty: "easy".to_owned(),
                completed_count: 1,
                timed_out_count: 1,
                best_time_seconds: Some(120),
                total_time_seconds: 420,
                total_hints_used: 1,
            }]
        );
    }

    #[test]
    fn refuses_snapshots_with_invalid_grid_shapes_or_locked_history_moves() {
        let store = GameStore::in_memory().expect("store should initialize");
        let mut snapshot = valid_snapshot("classic");
        snapshot.entries.pop();
        assert!(matches!(
            store.save_active_game(&snapshot),
            Err(StoreError::InvalidSnapshot(_))
        ));

        let mut snapshot = valid_snapshot("classic");
        snapshot.mode = "killer".to_owned();
        assert!(matches!(
            store.save_active_game(&snapshot),
            Err(StoreError::InvalidSnapshot(_))
        ));

        let mut timed = valid_snapshot("timed");
        timed.time_limit_seconds = Some(123);
        assert!(matches!(
            store.save_active_game(&timed),
            Err(StoreError::InvalidSnapshot(_))
        ));

        let mut snapshot = valid_snapshot("classic");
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
    fn validates_killer_snapshot_cage_coverage_targets_and_unique_solution() {
        let store = GameStore::in_memory().expect("store should initialize");
        let mut valid = valid_snapshot("killer");
        store
            .save_active_game(&valid)
            .expect("valid Killer snapshot should save");

        valid.killer_cages[0].target_sum = valid.killer_cages[0].target_sum.saturating_add(1);
        assert!(matches!(
            store.save_active_game(&valid),
            Err(StoreError::InvalidSnapshot(_))
        ));

        let mut missing_cell = valid_snapshot("killer");
        missing_cell.killer_cages[0].cells.pop();
        assert!(matches!(
            store.save_active_game(&missing_cell),
            Err(StoreError::InvalidSnapshot(_))
        ));
    }

    #[test]
    fn persists_validated_local_content_progress_and_rejects_invalid_payloads() {
        let store = GameStore::in_memory().expect("store should initialize");
        assert_eq!(store.load_content_progress("city-order-v1").unwrap(), None);
        store
            .save_content_progress("city-order-v1", r#"{"order":[3,1,2],"completed":1}"#)
            .unwrap();
        assert_eq!(
            store
                .load_content_progress("city-order-v1")
                .unwrap()
                .as_deref(),
            Some(r#"{"order":[3,1,2],"completed":1}"#)
        );
        assert!(store.save_content_progress("bad/id", "{} ").is_err());
        assert!(store.save_content_progress("valid-id", "not-json").is_err());
    }

    #[test]
    fn caches_and_deduplicates_pregenerated_puzzles() {
        let store = GameStore::in_memory().expect("store should initialize");
        store
            .push_pregenerated_puzzle("classic:master", 4, "111", r#"{"id":1}"#, 2)
            .unwrap();
        store
            .push_pregenerated_puzzle("classic:master", 4, "222", r#"{"id":2}"#, 2)
            .unwrap();
        // Max per key = 2, third insert should not exceed cap.
        store
            .push_pregenerated_puzzle("classic:master", 4, "333", r#"{"id":3}"#, 2)
            .unwrap();
        assert!(store.has_pregenerated_puzzle("classic:master", 4).unwrap());

        let excluded = HashSet::from([111_u64]);
        let popped = store
            .pop_pregenerated_puzzle("classic:master", 4, &excluded)
            .unwrap();
        assert_eq!(popped.as_deref(), Some(r#"{"id":2}"#));
        assert!(!store.has_pregenerated_puzzle("classic:master", 4).unwrap());

        store
            .push_pregenerated_puzzle("classic-seeded:easy:1", 4, "10", r#"{"seed":1}"#, 1)
            .unwrap();
        store
            .push_pregenerated_puzzle("classic-seeded:easy:2", 4, "20", r#"{"seed":2}"#, 1)
            .unwrap();
        store
            .trim_pregenerated_prefix("classic-seeded:", 1)
            .unwrap();
        assert_eq!(
            store
                .peek_pregenerated_puzzle("classic-seeded:easy:1", 4)
                .unwrap(),
            None
        );
        assert_eq!(
            store
                .peek_pregenerated_puzzle("classic-seeded:easy:2", 4)
                .unwrap()
                .as_deref(),
            Some(r#"{"seed":2}"#)
        );
    }

    #[test]
    fn round_trips_variant_snapshots_and_records_separate_stats() {
        use crate::domain::sudoku::generate_unique_variant;

        let store = GameStore::in_memory().expect("store should initialize");
        for (mode, variant) in [("sudoku-x", SudokuVariant::X), ("hyper", SudokuVariant::Hyper)] {
            let generated = generate_unique_variant(42, 40, variant)
                .expect("variant puzzle should generate");
            let snapshot = ActiveGameSnapshot {
                schema_version: SNAPSHOT_SCHEMA_VERSION,
                mode: mode.to_owned(),
                puzzle_id: generated.fingerprint.to_string(),
                seed: generated.seed.to_string(),
                generator_version: 1,
                fingerprint: generated.fingerprint.to_string(),
                difficulty: "easy".to_owned(),
                difficulty_rating: 120,
                highest_technique: "naked_single".to_owned(),
                daily_date: None,
                time_limit_seconds: None,
                remaining_seconds: None,
                timed_out: false,
                killer_cages: Vec::new(),
                content_id: None,
                content_item_id: None,
                content_level: None,
                puzzle: generated.puzzle.cells().to_vec(),
                solution: generated.solution.cells().to_vec(),
                entries: generated.puzzle.cells().to_vec(),
                notes: vec![Vec::new(); CELL_COUNT],
                elapsed_seconds: 30,
                hints_used: 0,
                mistakes: Some(0),
                completed: false,
                abandoned: false,
                undo_stack: Vec::new(),
                redo_stack: Vec::new(),
            };
            store
                .save_active_game(&snapshot)
                .expect("valid variant snapshot should persist");
            let loaded = store
                .load_active_game(mode)
                .expect("variant snapshot should load")
                .expect("variant snapshot should exist");
            assert_eq!(loaded.mode, mode);
            assert_eq!(loaded.puzzle, snapshot.puzzle);

            store
                .record_game_result(mode, "easy", true, false, 90, 1)
                .expect("variant stats should persist");
        }

        let stats = store.load_game_stats().expect("stats should load");
        assert!(stats.iter().any(|row| row.mode == "sudoku-x" && row.completed_count == 1));
        assert!(stats.iter().any(|row| row.mode == "hyper" && row.completed_count == 1));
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
        GameModeStatDto::export(&ts_rs::Config::default())
            .expect("TypeScript stats DTO export should succeed");
        DailyArchiveEntryDto::export(&ts_rs::Config::default())
            .expect("TypeScript DailyArchiveEntryDto export should succeed");
        DailySummaryDto::export(&ts_rs::Config::default())
            .expect("TypeScript DailySummaryDto export should succeed");
    }
}
