-- Phase 1 baseline.
--
-- Only foundation metadata lives here. Patient, encounter, billing, and other
-- clinical tables arrive in later phases with their own ordered migrations.
-- Never edit a migration after it has shipped; add a new numbered file.

CREATE TABLE app_meta (
    key TEXT PRIMARY KEY NOT NULL CHECK (length(key) > 0),
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT INTO app_meta (key, value, updated_at)
VALUES ('schema', '1', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));
