-- Phase 8: services, billing, payments, dues (thin vertical slice).

CREATE TABLE service_catalog (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT 'general',
    code TEXT NOT NULL DEFAULT '',
    default_price_minor INTEGER NOT NULL DEFAULT 0 CHECK (default_price_minor >= 0),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_service_catalog_active_name ON service_catalog(is_active, name);

CREATE TABLE invoices (
    id TEXT PRIMARY KEY,
    invoice_no TEXT UNIQUE,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    encounter_id TEXT REFERENCES encounters(id),
    status TEXT NOT NULL DEFAULT 'draft', -- draft|posted|void
    notes TEXT NOT NULL DEFAULT '',
    subtotal_minor INTEGER NOT NULL DEFAULT 0,
    discount_minor INTEGER NOT NULL DEFAULT 0,
    total_minor INTEGER NOT NULL DEFAULT 0,
    paid_minor INTEGER NOT NULL DEFAULT 0,
    due_minor INTEGER NOT NULL DEFAULT 0,
    posted_at TEXT,
    posted_by TEXT REFERENCES users(id),
    void_reason TEXT NOT NULL DEFAULT '',
    created_by TEXT REFERENCES users(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_invoices_patient ON invoices(patient_id, created_at DESC);
CREATE INDEX idx_invoices_status ON invoices(status, created_at DESC);

CREATE TABLE invoice_items (
    id TEXT PRIMARY KEY,
    invoice_id TEXT NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
    service_id TEXT REFERENCES service_catalog(id),
    description TEXT NOT NULL,
    quantity INTEGER NOT NULL DEFAULT 1 CHECK (quantity > 0),
    unit_price_minor INTEGER NOT NULL DEFAULT 0 CHECK (unit_price_minor >= 0),
    line_total_minor INTEGER NOT NULL DEFAULT 0 CHECK (line_total_minor >= 0),
    sort_order INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_invoice_items_invoice ON invoice_items(invoice_id, sort_order);

CREATE TABLE payments (
    id TEXT PRIMARY KEY,
    receipt_no TEXT UNIQUE,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
    method TEXT NOT NULL DEFAULT 'cash',
    notes TEXT NOT NULL DEFAULT '',
    received_at TEXT NOT NULL,
    received_by TEXT REFERENCES users(id),
    void_reason TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'posted' -- posted|void
);
CREATE INDEX idx_payments_patient ON payments(patient_id, received_at DESC);

CREATE TABLE payment_allocations (
    id TEXT PRIMARY KEY,
    payment_id TEXT NOT NULL REFERENCES payments(id) ON DELETE CASCADE,
    invoice_id TEXT NOT NULL REFERENCES invoices(id),
    amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
    created_at TEXT NOT NULL
);
CREATE INDEX idx_payment_allocations_payment ON payment_allocations(payment_id);
CREATE INDEX idx_payment_allocations_invoice ON payment_allocations(invoice_id);

INSERT OR IGNORE INTO number_sequences (key, prefix, next_value) VALUES ('invoices', 'INV-', 1001);
INSERT OR IGNORE INTO number_sequences (key, prefix, next_value) VALUES ('receipts', 'RCP-', 1001);

INSERT OR IGNORE INTO permissions (code, description) VALUES
    ('billing.manage', 'Create/post invoices and manage billing'),
    ('payments.receive', 'Receive payments and manage allocations');

INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, p.code, 'clinic' FROM roles r JOIN permissions p ON p.code IN ('billing.manage','payments.receive')
WHERE r.key IN ('owner','administrator','receptionist','accountant');

UPDATE app_meta
SET value = '8', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
