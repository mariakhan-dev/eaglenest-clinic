-- Phase 6: prescriptions and medicine catalog (thin vertical slice).
-- Medicines are data-driven catalog entries editable in Settings.
-- Prescriptions link to a finalized encounter; finalized prescriptions get immutable snapshots.

CREATE TABLE medicines (
    id TEXT PRIMARY KEY NOT NULL,
    display_name TEXT NOT NULL,
    generic_name TEXT NOT NULL DEFAULT '',
    strength TEXT NOT NULL DEFAULT '',
    form TEXT NOT NULL DEFAULT '',
    route TEXT NOT NULL DEFAULT '',
    default_instructions TEXT NOT NULL DEFAULT '',
    is_favorite INTEGER NOT NULL DEFAULT 0 CHECK (is_favorite IN (0, 1)),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    updated_by TEXT REFERENCES users(id)
);
CREATE INDEX idx_medicines_name ON medicines(display_name);
CREATE INDEX idx_medicines_active ON medicines(is_active, is_favorite, display_name);

CREATE TABLE prescriptions (
    id TEXT PRIMARY KEY NOT NULL,
    encounter_id TEXT NOT NULL REFERENCES encounters(id),
    patient_id TEXT NOT NULL REFERENCES patients(id),
    doctor_id TEXT REFERENCES users(id),
    status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'finalized', 'amended', 'voided')),
    revision INTEGER NOT NULL DEFAULT 1,
    prescription_no TEXT,
    diagnosis_text TEXT NOT NULL DEFAULT '',
    advice TEXT NOT NULL DEFAULT '',
    follow_up_text TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    finalized_at TEXT,
    finalized_by TEXT REFERENCES users(id),
    current_snapshot_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    updated_by TEXT REFERENCES users(id)
);
CREATE INDEX idx_prescriptions_patient ON prescriptions(patient_id, updated_at DESC);
CREATE INDEX idx_prescriptions_encounter ON prescriptions(encounter_id);

CREATE TABLE prescription_items (
    id TEXT PRIMARY KEY NOT NULL,
    prescription_id TEXT NOT NULL REFERENCES prescriptions(id) ON DELETE CASCADE,
    medicine_id TEXT REFERENCES medicines(id),
    medicine_name TEXT NOT NULL,
    generic_name TEXT NOT NULL DEFAULT '',
    strength TEXT NOT NULL DEFAULT '',
    form TEXT NOT NULL DEFAULT '',
    dose TEXT NOT NULL DEFAULT '',
    route TEXT NOT NULL DEFAULT '',
    frequency TEXT NOT NULL DEFAULT '',
    duration TEXT NOT NULL DEFAULT '',
    quantity TEXT NOT NULL DEFAULT '',
    timing TEXT NOT NULL DEFAULT '',
    instructions TEXT NOT NULL DEFAULT '',
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_prescription_items_rx ON prescription_items(prescription_id, sort_order);

CREATE TABLE prescription_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    prescription_id TEXT NOT NULL REFERENCES prescriptions(id),
    revision INTEGER NOT NULL,
    saved_at TEXT NOT NULL,
    saved_by TEXT REFERENCES users(id),
    source TEXT NOT NULL DEFAULT 'autosave' CHECK (source IN ('autosave', 'manual', 'create', 'amend')),
    payload_json TEXT NOT NULL,
    UNIQUE(prescription_id, revision)
);

CREATE TABLE prescription_snapshots (
    id TEXT PRIMARY KEY NOT NULL,
    prescription_id TEXT NOT NULL REFERENCES prescriptions(id),
    version INTEGER NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('finalized', 'amendment')),
    reason TEXT NOT NULL DEFAULT '',
    snapshot_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    author_name TEXT NOT NULL,
    UNIQUE(prescription_id, version)
);
CREATE INDEX idx_prescription_snapshots_rx ON prescription_snapshots(prescription_id, version DESC);

INSERT OR IGNORE INTO number_sequences (key, prefix, next_value) VALUES ('prescriptions', 'RX-', 1001);

INSERT OR IGNORE INTO settings (key, value, updated_at) VALUES
('prescription.paperSize', 'A5', strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
('prescription.footer', '', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));

-- Ensure prescriptions.create permission exists for role mapping clarity (thin: doctor/owner already have finalize).
INSERT OR IGNORE INTO permissions (code, description) VALUES ('prescriptions.create', 'Create and edit prescription drafts');
INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT 'role-owner', 'prescriptions.create', 'all' WHERE EXISTS (SELECT 1 FROM roles WHERE id='role-owner');
INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT 'role-admin', 'prescriptions.create', 'all' WHERE EXISTS (SELECT 1 FROM roles WHERE id='role-admin');
INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT 'role-doctor', 'prescriptions.create', 'own' WHERE EXISTS (SELECT 1 FROM roles WHERE id='role-doctor');

UPDATE app_meta
SET value = '6', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
