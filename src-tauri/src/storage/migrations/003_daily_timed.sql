CREATE TABLE daily_puzzles (
    date_iso TEXT PRIMARY KEY NOT NULL,
    generator_version INTEGER NOT NULL,
    difficulty TEXT NOT NULL,
    snapshot_json TEXT NOT NULL,
    completed INTEGER NOT NULL DEFAULT 0,
    completed_at TEXT,
    elapsed_seconds INTEGER NOT NULL DEFAULT 0,
    hints_used INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

ALTER TABLE game_stats ADD COLUMN timed_out_count INTEGER NOT NULL DEFAULT 0;
