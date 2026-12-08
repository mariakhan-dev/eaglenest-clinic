-- Phase 10: WhatsApp manual reminders/broadcast support (no automatic send path).
-- Adds templates, communication log, contact consent/opt-out fields, and expands reminder statuses.

ALTER TABLE patients ADD COLUMN whatsapp_consent INTEGER NOT NULL DEFAULT 0 CHECK (whatsapp_consent IN (0,1));
ALTER TABLE patients ADD COLUMN whatsapp_opt_out INTEGER NOT NULL DEFAULT 0 CHECK (whatsapp_opt_out IN (0,1));
ALTER TABLE patients ADD COLUMN whatsapp_notes TEXT NOT NULL DEFAULT '';

CREATE TABLE whatsapp_templates (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    purpose TEXT NOT NULL,
    language TEXT NOT NULL DEFAULT 'en',
    body TEXT NOT NULL,
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)),
    is_default INTEGER NOT NULL DEFAULT 0 CHECK (is_default IN (0,1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE UNIQUE INDEX idx_whatsapp_templates_name_lang ON whatsapp_templates(name COLLATE NOCASE, language);

CREATE TABLE communication_log (
    id TEXT PRIMARY KEY,
    patient_id TEXT REFERENCES patients(id),
    reminder_id TEXT REFERENCES reminder_jobs(id),
    template_id TEXT REFERENCES whatsapp_templates(id),
    channel TEXT NOT NULL DEFAULT 'whatsapp_manual',
    phone TEXT NOT NULL DEFAULT '',
    rendered_message TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL, -- prepared|opened|manually_sent|skipped|failed|copied
    reason TEXT NOT NULL DEFAULT '',
    actor_id TEXT REFERENCES users(id),
    created_at TEXT NOT NULL
);
CREATE INDEX idx_communication_log_patient ON communication_log(patient_id, created_at DESC);
CREATE INDEX idx_communication_log_reminder ON communication_log(reminder_id, created_at DESC);

-- Expand reminder_jobs status check to include manual WhatsApp outcomes.
PRAGMA foreign_keys=OFF;
CREATE TABLE reminder_jobs_new (
    id TEXT PRIMARY KEY NOT NULL,
    source_type TEXT NOT NULL CHECK (source_type IN ('appointment', 'follow_up')),
    source_id TEXT NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    doctor_id TEXT REFERENCES users(id),
    due_at TEXT NOT NULL,
    channel TEXT NOT NULL DEFAULT 'whatsapp_manual' CHECK (channel = 'whatsapp_manual'),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'prepared', 'opened', 'manually_sent', 'skipped', 'failed', 'cancelled', 'expired')),
    message_hint TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    resolved_at TEXT,
    resolved_by TEXT REFERENCES users(id)
);
INSERT INTO reminder_jobs_new SELECT id,source_type,source_id,patient_id,doctor_id,due_at,channel,status,message_hint,created_at,updated_at,resolved_at,resolved_by FROM reminder_jobs;
DROP TABLE reminder_jobs;
ALTER TABLE reminder_jobs_new RENAME TO reminder_jobs;
CREATE INDEX idx_reminder_jobs_status ON reminder_jobs(status, due_at);
CREATE UNIQUE INDEX idx_reminder_jobs_source ON reminder_jobs(source_type, source_id, channel);
PRAGMA foreign_keys=ON;

INSERT OR IGNORE INTO permissions (code, description) VALUES
    ('reminders.manage', 'Manage reminder queue and manual WhatsApp communication'),
    ('templates.manage', 'Manage WhatsApp message templates');

INSERT OR IGNORE INTO role_permissions (role_id, permission_code, scope)
SELECT r.id, p.code, 'clinic' FROM roles r JOIN permissions p ON p.code IN ('reminders.manage','templates.manage')
WHERE r.key IN ('owner','administrator','receptionist');

INSERT OR IGNORE INTO whatsapp_templates (id,name,purpose,language,body,is_active,is_default,created_at,updated_at) VALUES
    ('tpl-appt-en','Appointment reminder','appointment_reminder','en','Hello {{patientName}}, this is {{clinicName}}. Reminder: your appointment is on {{appointmentDate}} at {{appointmentTime}}. Please reply/call {{clinicPhone}} if you need to reschedule.',1,1,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    ('tpl-appt-ur','Appointment reminder','appointment_reminder','ur','السلام علیکم {{patientName}}، {{clinicName}} کی طرف سے یاددہانی: آپ کی اپائنٹمنٹ {{appointmentDate}} کو {{appointmentTime}} پر ہے۔ تبدیلی کے لیے {{clinicPhone}} پر رابطہ کریں۔',1,1,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now')),
    ('tpl-followup-en','Follow-up reminder','follow_up','en','Hello {{patientName}}, this is {{clinicName}}. You have a follow-up due on {{followUpDate}}. Please contact {{clinicPhone}} to schedule.',1,1,strftime('%Y-%m-%dT%H:%M:%fZ','now'),strftime('%Y-%m-%dT%H:%M:%fZ','now'));

UPDATE app_meta SET value = '10', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE key='schema';
