CREATE TABLE content_progress (
    content_id TEXT PRIMARY KEY NOT NULL,
    progress_json TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
