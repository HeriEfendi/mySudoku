CREATE TABLE IF NOT EXISTS pregenerated_puzzles (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    cache_key TEXT NOT NULL,
    generator_version INTEGER NOT NULL,
    fingerprint TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE INDEX IF NOT EXISTS idx_pregenerated_puzzles_lookup
    ON pregenerated_puzzles(cache_key, generator_version, id);
