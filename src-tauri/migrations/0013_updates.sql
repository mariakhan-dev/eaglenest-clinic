-- Phase 14: signed online update history (metadata only; no patient content).
CREATE TABLE IF NOT EXISTS update_history (
  id TEXT PRIMARY KEY,
  checked_at TEXT NOT NULL,
  channel TEXT NOT NULL,
  result TEXT NOT NULL,          -- no_update | available | downloaded | installing | installed | failed | offline
  from_version TEXT NOT NULL,
  to_version TEXT,
  release_notes TEXT,
  error_code TEXT,
  error_message TEXT,
  created_by TEXT,
  correlation_id TEXT
);
CREATE INDEX IF NOT EXISTS idx_update_history_checked_at ON update_history(checked_at DESC);
CREATE INDEX IF NOT EXISTS idx_update_history_result ON update_history(result);

INSERT OR REPLACE INTO app_meta (key, value, updated_at) VALUES ('schema', '13', strftime('%Y-%m-%dT%H:%M:%fZ','now'));
