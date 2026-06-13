/// Initializes all SQLite tables for the memory system.
/// Uses WAL mode for better concurrent read performance.
pub const INIT_SQL: &str = "
PRAGMA journal_mode=WAL;
PRAGMA foreign_keys=ON;

-- Structured: system snapshots (CPU, memory, disk usage patterns)
CREATE TABLE IF NOT EXISTS system_snapshots (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    recorded_at TEXT    NOT NULL,
    cpu_usage   REAL    NOT NULL,
    mem_used    INTEGER NOT NULL,
    mem_total   INTEGER NOT NULL,
    swap_used   INTEGER NOT NULL,
    top_apps    TEXT    NOT NULL  -- JSON array of ApplicationSummary
);

-- Structured: event history log
CREATE TABLE IF NOT EXISTS event_log (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id    TEXT    NOT NULL UNIQUE,
    recorded_at TEXT    NOT NULL,
    event_type  TEXT    NOT NULL,
    source      TEXT    NOT NULL,
    metadata    TEXT    NOT NULL  -- JSON map
);

-- Structured: user behaviour (what intents the user triggered and outcomes)
CREATE TABLE IF NOT EXISTS user_actions (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    recorded_at TEXT    NOT NULL,
    raw_text    TEXT    NOT NULL,
    intent_name TEXT    NOT NULL,
    tool_used   TEXT,
    result_json TEXT,
    success     INTEGER NOT NULL DEFAULT 1
);

-- Semantic: full-text search index over event log + user actions
CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
    doc_id   UNINDEXED,
    doc_type,
    content
);

-- Security: secure audit log for sensitive system events and escalations
CREATE TABLE IF NOT EXISTS audit_logs (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    recorded_at TEXT    NOT NULL,
    event_type  TEXT    NOT NULL,
    details     TEXT    NOT NULL,
    severity    TEXT    NOT NULL
);
";
