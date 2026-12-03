CREATE TABLE recent_fingerprints (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    mode TEXT NOT NULL,
    difficulty TEXT NOT NULL,
    fingerprint TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_recent_fingerprints_scope
    ON recent_fingerprints (mode, difficulty, id DESC);

CREATE TABLE preferences (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE game_stats (
    mode TEXT NOT NULL,
    difficulty TEXT NOT NULL,
    completed_count INTEGER NOT NULL DEFAULT 0,
    best_time_seconds INTEGER,
    total_time_seconds INTEGER NOT NULL DEFAULT 0,
    total_hints_used INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (mode, difficulty)
);
