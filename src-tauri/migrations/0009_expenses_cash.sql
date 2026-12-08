-- Phase 9: expenses and cash sessions (thin vertical slice).

CREATE TABLE expense_categories (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE UNIQUE INDEX idx_expense_categories_name ON expense_categories(name COLLATE NOCASE);

CREATE TABLE expenses (
    id TEXT PRIMARY KEY,
    category_id TEXT NOT NULL REFERENCES expense_categories(id),
    amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
    paid_at TEXT NOT NULL,
    method TEXT NOT NULL DEFAULT 'cash',
    payee TEXT NOT NULL DEFAULT '',
    reference TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'posted', -- posted|void
    void_reason TEXT NOT NULL DEFAULT '',
    created_by TEXT REFERENCES users(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_expenses_paid_at ON expenses(paid_at DESC);
CREATE INDEX idx_expenses_status ON expenses(status, paid_at DESC);

CREATE TABLE cash_sessions (
    id TEXT PRIMARY KEY,
    opened_by TEXT REFERENCES users(id),
    opened_at TEXT NOT NULL,
    opening_minor INTEGER NOT NULL CHECK (opening_minor >= 0),
    status TEXT NOT NULL DEFAULT 'open', -- open|closed
    closed_by TEXT REFERENCES users(id),
    closed_at TEXT,
    counted_minor INTEGER,
    expected_minor INTEGER,
    variance_minor INTEGER,
    notes TEXT NOT NULL DEFAULT '',
    close_reason TEXT NOT NULL DEFAULT ''
);
CREATE INDEX idx_cash_sessions_status ON cash_sessions(status, opened_at DESC);

INSERT OR IGNORE INTO permissions (code, description) VALUES
    ('expenses.manage', 'Manage expense categories and expense entries'),
    ('cash.manage', 'Open and close cash sessions');

INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, p.code, 'clinic' FROM roles r JOIN permissions p ON p.code IN ('expenses.manage','cash.manage')
WHERE r.key IN ('owner','administrator','accountant');

UPDATE app_meta
SET value = '9', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
