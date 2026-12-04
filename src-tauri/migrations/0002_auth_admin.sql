-- Phase 2: setup, accounts, roles, permissions, audit, and typed settings.
--
-- Security invariants:
--   * passwords are stored only as Argon2id hashes;
--   * audit_log is append-only (enforced by triggers);
--   * settings changes keep a redacted history;
--   * every clinic-varying default is a settings row, not a code constant.

CREATE TABLE roles (
    id TEXT PRIMARY KEY NOT NULL,
    key TEXT NOT NULL UNIQUE CHECK (length(key) > 0),
    name TEXT NOT NULL CHECK (length(name) > 0),
    description TEXT NOT NULL DEFAULT '',
    is_system INTEGER NOT NULL DEFAULT 0 CHECK (is_system IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE permissions (
    code TEXT PRIMARY KEY NOT NULL,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE role_permissions (
    role_id TEXT NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    permission_code TEXT NOT NULL REFERENCES permissions(code) ON DELETE CASCADE,
    scope TEXT NOT NULL DEFAULT 'clinic' CHECK (scope IN ('own', 'clinic', 'all')),
    PRIMARY KEY (role_id, permission_code)
);

CREATE TABLE users (
    id TEXT PRIMARY KEY NOT NULL,
    username TEXT NOT NULL UNIQUE COLLATE NOCASE,
    display_name TEXT NOT NULL CHECK (length(display_name) > 0),
    password_hash TEXT NOT NULL,
    role_id TEXT NOT NULL REFERENCES roles(id),
    is_owner INTEGER NOT NULL DEFAULT 0 CHECK (is_owner IN (0, 1)),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    failed_attempts INTEGER NOT NULL DEFAULT 0 CHECK (failed_attempts >= 0),
    locked_until TEXT,
    must_change_password INTEGER NOT NULL DEFAULT 0 CHECK (must_change_password IN (0, 1)),
    last_login_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_users_role ON users(role_id);
CREATE INDEX idx_users_active ON users(is_active, is_owner);

CREATE TABLE audit_log (
    id TEXT PRIMARY KEY NOT NULL,
    occurred_at TEXT NOT NULL,
    actor_user_id TEXT,
    actor_name TEXT NOT NULL,
    action TEXT NOT NULL,
    target_type TEXT,
    target_id TEXT,
    outcome TEXT NOT NULL CHECK (outcome IN ('success', 'failure', 'denied')),
    summary TEXT NOT NULL DEFAULT '',
    correlation_id TEXT
);

CREATE INDEX idx_audit_occurred ON audit_log(occurred_at DESC);
CREATE INDEX idx_audit_action ON audit_log(action, occurred_at DESC);
CREATE INDEX idx_audit_actor ON audit_log(actor_user_id, occurred_at DESC);

CREATE TRIGGER audit_log_no_update
BEFORE UPDATE ON audit_log
BEGIN
    SELECT RAISE(ABORT, 'audit_log is append-only');
END;

CREATE TRIGGER audit_log_no_delete
BEFORE DELETE ON audit_log
BEGIN
    SELECT RAISE(ABORT, 'audit_log is append-only');
END;

CREATE TABLE settings (
    key TEXT PRIMARY KEY NOT NULL CHECK (length(key) > 0),
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    updated_by TEXT
);

CREATE TABLE settings_history (
    id TEXT PRIMARY KEY NOT NULL,
    key TEXT NOT NULL,
    old_value TEXT,
    new_value TEXT NOT NULL,
    changed_at TEXT NOT NULL,
    changed_by TEXT,
    correlation_id TEXT
);

CREATE INDEX idx_settings_history_key ON settings_history(key, changed_at DESC);

-- Seed permissions. Descriptions are stable labels, not policy.
INSERT INTO permissions (code, description) VALUES
    ('dashboard.view', 'View the operational dashboard'),
    ('patients.view', 'View patient records'),
    ('patients.create', 'Register and edit patient records'),
    ('patients.export', 'Export patient data'),
    ('appointments.manage', 'Book, reschedule and cancel appointments'),
    ('queue.manage', 'Manage the waiting queue and tokens'),
    ('encounters.create', 'Create and edit consultation drafts'),
    ('encounters.finalize', 'Finalize clinical encounters'),
    ('prescriptions.finalize', 'Finalize prescriptions'),
    ('billing.post', 'Post invoices and billing documents'),
    ('payments.receive', 'Receive payments and issue receipts'),
    ('discount.override', 'Approve discounts above policy'),
    ('expenses.post', 'Record and void expenses'),
    ('inventory.adjust', 'Adjust stock and inventory records'),
    ('messages.broadcast.approve', 'Approve WhatsApp broadcasts'),
    ('reports.finance', 'View financial reports'),
    ('settings.manage', 'Change clinic settings and catalogs'),
    ('users.manage', 'Manage users, roles and access'),
    ('audit.view', 'Search the audit log'),
    ('backup.restore', 'Create and restore backups'),
    ('license.manage', 'Import and manage the EagleNest license'),
    ('updates.install', 'Install signed application updates');

-- Seed system roles. Clinics may clone roles later; these keys stay stable.
INSERT INTO roles (id, key, name, description, is_system, created_at, updated_at) VALUES
    ('role-owner', 'owner', 'Owner', 'Clinic owner with protected safeguards', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-administrator', 'administrator', 'Administrator', 'Daily administration short of license ownership', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-doctor', 'doctor', 'Doctor', 'Clinical care for own patients', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-receptionist', 'receptionist', 'Receptionist', 'Registration, appointments, queue and payments', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-nurse', 'nurse', 'Nurse / Assistant', 'Assist visits and record vitals', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-accountant', 'accountant', 'Accountant', 'Billing, payments, expenses and finance reports', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-pharmacist', 'pharmacist', 'Pharmacist / Storekeeper', 'Stock and dispensing support', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    ('role-viewer', 'viewer', 'Viewer / Auditor', 'Read-only oversight', 1,
     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));

-- Owner: every permission, full scope.
INSERT INTO role_permissions (role_id, permission_code, scope)
SELECT 'role-owner', code, 'all' FROM permissions;

-- Administrator: every permission except license custody.
INSERT INTO role_permissions (role_id, permission_code, scope)
SELECT 'role-administrator', code, CASE WHEN code IN ('patients.export', 'backup.restore', 'updates.install') THEN 'all' ELSE 'clinic' END
FROM permissions WHERE code <> 'license.manage';

INSERT INTO role_permissions (role_id, permission_code, scope) VALUES
    ('role-doctor', 'dashboard.view', 'clinic'),
    ('role-doctor', 'patients.view', 'clinic'),
    ('role-doctor', 'patients.create', 'clinic'),
    ('role-doctor', 'appointments.manage', 'own'),
    ('role-doctor', 'queue.manage', 'own'),
    ('role-doctor', 'encounters.create', 'own'),
    ('role-doctor', 'encounters.finalize', 'own'),
    ('role-doctor', 'prescriptions.finalize', 'own'),
    ('role-doctor', 'patients.export', 'own');

INSERT INTO role_permissions (role_id, permission_code, scope) VALUES
    ('role-receptionist', 'dashboard.view', 'clinic'),
    ('role-receptionist', 'patients.view', 'clinic'),
    ('role-receptionist', 'patients.create', 'clinic'),
    ('role-receptionist', 'appointments.manage', 'clinic'),
    ('role-receptionist', 'queue.manage', 'clinic'),
    ('role-receptionist', 'billing.post', 'clinic'),
    ('role-receptionist', 'payments.receive', 'clinic');

INSERT INTO role_permissions (role_id, permission_code, scope) VALUES
    ('role-nurse', 'dashboard.view', 'clinic'),
    ('role-nurse', 'patients.view', 'clinic'),
    ('role-nurse', 'queue.manage', 'clinic'),
    ('role-nurse', 'encounters.create', 'own');

INSERT INTO role_permissions (role_id, permission_code, scope) VALUES
    ('role-accountant', 'dashboard.view', 'clinic'),
    ('role-accountant', 'patients.view', 'clinic'),
    ('role-accountant', 'billing.post', 'clinic'),
    ('role-accountant', 'payments.receive', 'clinic'),
    ('role-accountant', 'expenses.post', 'clinic'),
    ('role-accountant', 'reports.finance', 'clinic');

INSERT INTO role_permissions (role_id, permission_code, scope) VALUES
    ('role-pharmacist', 'dashboard.view', 'clinic'),
    ('role-pharmacist', 'patients.view', 'clinic'),
    ('role-pharmacist', 'inventory.adjust', 'clinic');

INSERT INTO role_permissions (role_id, permission_code, scope) VALUES
    ('role-viewer', 'dashboard.view', 'clinic'),
    ('role-viewer', 'patients.view', 'clinic'),
    ('role-viewer', 'audit.view', 'clinic');

-- Typed defaults. Clinic identity values are written by setup, not seeded.
INSERT INTO settings (key, value, updated_at, updated_by) VALUES
    ('security.inactivityMinutes', '15', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL),
    ('clinic.timezone', 'Asia/Karachi', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL),
    ('clinic.currency', 'PKR', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL),
    ('clinic.defaultLocale', 'en', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL);

-- Record the applied schema version for support/diagnostics.
UPDATE app_meta
SET value = '2', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
