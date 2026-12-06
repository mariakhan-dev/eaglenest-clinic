-- Phase 5: encounters / consultations (thin vertical slice).
-- Drafts autosave with revision checks; finalized encounters keep immutable snapshots.
-- Amendments append new snapshots; original finalized content is never overwritten.

CREATE TABLE encounters (
    id TEXT PRIMARY KEY NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    appointment_id TEXT REFERENCES appointments(id),
    doctor_id TEXT REFERENCES users(id),
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'finalized', 'amended', 'voided')),
    revision INTEGER NOT NULL DEFAULT 1,
    chief_complaint TEXT NOT NULL DEFAULT '',
    history TEXT NOT NULL DEFAULT '',
    examination TEXT NOT NULL DEFAULT '',
    assessment TEXT NOT NULL DEFAULT '',
    diagnosis TEXT NOT NULL DEFAULT '',
    plan TEXT NOT NULL DEFAULT '',
    advice TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    vitals_json TEXT NOT NULL DEFAULT '{}',
    follow_up_date TEXT,
    follow_up_reason TEXT NOT NULL DEFAULT '',
    finalized_at TEXT,
    finalized_by TEXT REFERENCES users(id),
    current_snapshot_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    updated_by TEXT REFERENCES users(id)
);

CREATE INDEX idx_encounters_patient ON encounters(patient_id, updated_at DESC);
CREATE INDEX idx_encounters_appointment ON encounters(appointment_id);
CREATE INDEX idx_encounters_status ON encounters(status, updated_at DESC);

CREATE TABLE encounter_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    encounter_id TEXT NOT NULL REFERENCES encounters(id),
    revision INTEGER NOT NULL,
    saved_at TEXT NOT NULL,
    saved_by TEXT REFERENCES users(id),
    source TEXT NOT NULL DEFAULT 'autosave' CHECK (source IN ('autosave', 'manual', 'create', 'amend')),
    payload_json TEXT NOT NULL,
    UNIQUE(encounter_id, revision)
);

CREATE INDEX idx_encounter_revisions_encounter ON encounter_revisions(encounter_id, revision DESC);

CREATE TABLE encounter_snapshots (
    id TEXT PRIMARY KEY NOT NULL,
    encounter_id TEXT NOT NULL REFERENCES encounters(id),
    version INTEGER NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('finalized', 'amendment')),
    reason TEXT NOT NULL DEFAULT '',
    snapshot_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    author_name TEXT NOT NULL,
    UNIQUE(encounter_id, version)
);

CREATE INDEX idx_encounter_snapshots_encounter ON encounter_snapshots(encounter_id, version DESC);

-- Optional linkage from follow-ups created during encounter finalization.
ALTER TABLE follow_ups ADD COLUMN source_encounter_id TEXT REFERENCES encounters(id);

UPDATE app_meta
SET value = '5', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
