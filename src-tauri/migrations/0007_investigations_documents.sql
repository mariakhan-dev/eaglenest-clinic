-- Phase 7: investigations, results, referrals, clinical documents (thin vertical slice).

CREATE TABLE investigation_catalog (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT 'laboratory',
    code TEXT NOT NULL DEFAULT '',
    default_instruction TEXT NOT NULL DEFAULT '',
    specimen TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_investigation_catalog_active_name ON investigation_catalog(is_active, name);

CREATE TABLE investigation_orders (
    id TEXT PRIMARY KEY,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    encounter_id TEXT REFERENCES encounters(id),
    doctor_id TEXT REFERENCES users(id),
    status TEXT NOT NULL DEFAULT 'ordered', -- ordered|result_received|reviewed|closed|cancelled
    clinical_indication TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    ordered_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    reviewed_at TEXT,
    reviewed_by TEXT REFERENCES users(id),
    cancelled_reason TEXT NOT NULL DEFAULT ''
);
CREATE INDEX idx_investigation_orders_patient ON investigation_orders(patient_id, ordered_at DESC);
CREATE INDEX idx_investigation_orders_status ON investigation_orders(status, ordered_at DESC);

CREATE TABLE investigation_order_items (
    id TEXT PRIMARY KEY,
    order_id TEXT NOT NULL REFERENCES investigation_orders(id) ON DELETE CASCADE,
    catalog_id TEXT REFERENCES investigation_catalog(id),
    item_name TEXT NOT NULL,
    instruction TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'ordered', -- ordered|result_received|reviewed|cancelled
    sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_investigation_order_items_order ON investigation_order_items(order_id, sort_order);

CREATE TABLE investigation_results (
    id TEXT PRIMARY KEY,
    order_id TEXT NOT NULL REFERENCES investigation_orders(id) ON DELETE CASCADE,
    item_id TEXT REFERENCES investigation_order_items(id) ON DELETE SET NULL,
    summary TEXT NOT NULL DEFAULT '',
    observed_at TEXT NOT NULL DEFAULT '',
    external_facility TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    abnormal_flag TEXT NOT NULL DEFAULT '', -- manual label only; never inferred
    attachment_name TEXT NOT NULL DEFAULT '',
    attachment_path TEXT NOT NULL DEFAULT '',
    attachment_mime TEXT NOT NULL DEFAULT '',
    attachment_size INTEGER NOT NULL DEFAULT 0,
    attachment_sha256 TEXT NOT NULL DEFAULT '',
    received_by TEXT REFERENCES users(id),
    received_at TEXT NOT NULL,
    reviewed_by TEXT REFERENCES users(id),
    reviewed_at TEXT
);
CREATE INDEX idx_investigation_results_order ON investigation_results(order_id, received_at DESC);

CREATE TABLE document_templates (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL DEFAULT 'custom', -- referral|certificate|visit_summary|instruction|custom
    body TEXT NOT NULL DEFAULT '',
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE clinical_documents (
    id TEXT PRIMARY KEY,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    encounter_id TEXT REFERENCES encounters(id),
    template_id TEXT REFERENCES document_templates(id),
    kind TEXT NOT NULL DEFAULT 'custom',
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft', -- draft|finalized|amended|void
    revision INTEGER NOT NULL DEFAULT 1,
    snapshot_json TEXT NOT NULL DEFAULT '',
    finalized_at TEXT,
    finalized_by TEXT REFERENCES users(id),
    void_reason TEXT NOT NULL DEFAULT '',
    amended_reason TEXT NOT NULL DEFAULT '',
    created_by TEXT REFERENCES users(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_clinical_documents_patient ON clinical_documents(patient_id, updated_at DESC);

CREATE TABLE referrals (
    id TEXT PRIMARY KEY,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    encounter_id TEXT REFERENCES encounters(id),
    referred_to TEXT NOT NULL DEFAULT '',
    specialty TEXT NOT NULL DEFAULT '',
    reason TEXT NOT NULL DEFAULT '',
    urgency TEXT NOT NULL DEFAULT 'routine',
    summary TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'open', -- open|sent|closed|cancelled
    created_by TEXT REFERENCES users(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_referrals_patient ON referrals(patient_id, created_at DESC);

INSERT OR IGNORE INTO number_sequences (key, prefix, next_value) VALUES ('documents', 'DOC-', 1001);

INSERT OR IGNORE INTO permissions (code, description) VALUES
    ('investigations.manage', 'Create/update investigation orders and results'),
    ('documents.manage', 'Create/finalize clinical documents and referrals');

INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, p.code, 'clinic' FROM roles r JOIN permissions p ON p.code IN ('investigations.manage','documents.manage')
WHERE r.key IN ('owner','administrator','doctor');

INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, 'investigations.manage', 'clinic' FROM roles r WHERE r.key='receptionist';

UPDATE app_meta
SET value = '7', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
