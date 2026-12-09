-- Phase 12: reports/printing hardening (thin slice)

INSERT OR IGNORE INTO permissions (code, description) VALUES
    ('reports.view', 'View operational and management reports'),
    ('reports.export', 'Export reports and data extracts');

-- Owner/Admin/Accountant get finance+export; doctor/receptionist/nurse/viewer get view (scoped by UI/commands)
INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, 'reports.view', 'clinic' FROM roles r WHERE r.key IN ('owner','administrator','accountant','doctor','receptionist','nurse','viewer');
INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, 'reports.export', 'clinic' FROM roles r WHERE r.key IN ('owner','administrator','accountant');

-- ensure existing finance permission holders also have reports.view/export
INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT rp.role_id, 'reports.view', rp.scope FROM role_permissions rp WHERE rp.permission_code = 'reports.finance';

INSERT OR IGNORE INTO settings (key, value, updated_at, updated_by) VALUES
    ('print.invoice.paper', 'A4', strftime('%Y-%m-%dT%H:%M:%fZ','now'), NULL),
    ('print.invoice.marginMm', '12', strftime('%Y-%m-%dT%H:%M:%fZ','now'), NULL),
    ('print.invoice.footer', '', strftime('%Y-%m-%dT%H:%M:%fZ','now'), NULL),
    ('print.receipt.paper', 'A5', strftime('%Y-%m-%dT%H:%M:%fZ','now'), NULL),
    ('print.receipt.marginMm', '10', strftime('%Y-%m-%dT%H:%M:%fZ','now'), NULL),
    ('print.receipt.footer', '', strftime('%Y-%m-%dT%H:%M:%fZ','now'), NULL);

UPDATE app_meta SET value = '11', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE key='schema';
