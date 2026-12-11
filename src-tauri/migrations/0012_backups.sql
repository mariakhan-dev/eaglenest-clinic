-- Phase 13: local backup history (manual/verified backups; no cloud sync)
CREATE TABLE IF NOT EXISTS backup_history (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,              -- manual | pre_migration | pre_update | scheduled | on_close
  status TEXT NOT NULL,            -- success | failed | verified
  destination_path TEXT NOT NULL,  -- final package directory (local/safe)
  package_name TEXT NOT NULL,
  manifest_json TEXT NOT NULL DEFAULT '{}',
  checksum_sha256 TEXT NOT NULL DEFAULT '',
  bytes_total INTEGER NOT NULL DEFAULT 0,
  schema_version INTEGER NOT NULL DEFAULT 0,
  app_version TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL,
  created_by TEXT,
  verified_at TEXT,
  error_message TEXT
);
CREATE INDEX IF NOT EXISTS idx_backup_history_created_at ON backup_history(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_backup_history_status ON backup_history(status);

INSERT OR REPLACE INTO app_meta (key, value, updated_at) VALUES ('schema', '12', strftime('%Y-%m-%dT%H:%M:%fZ','now'));
