-- Phase 4: follow-ups, schedules/closures, and reminder job production.
--
-- Reminder jobs are local records only. No message is sent automatically.
-- WhatsApp/manual delivery is Phase 10; this phase only produces truthful jobs.

CREATE TABLE follow_ups (
    id TEXT PRIMARY KEY NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    doctor_id TEXT REFERENCES users(id),
    source_appointment_id TEXT REFERENCES appointments(id),
    due_date TEXT NOT NULL,
    reason TEXT NOT NULL DEFAULT '',
    priority TEXT NOT NULL DEFAULT 'normal' CHECK (priority IN ('normal', 'high', 'urgent')),
    status TEXT NOT NULL DEFAULT 'due' CHECK (status IN ('due', 'scheduled', 'completed', 'missed', 'cancelled')),
    notes TEXT NOT NULL DEFAULT '',
    scheduled_appointment_id TEXT REFERENCES appointments(id),
    completed_appointment_id TEXT REFERENCES appointments(id),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    updated_by TEXT REFERENCES users(id)
);

CREATE INDEX idx_follow_ups_due ON follow_ups(status, due_date);
CREATE INDEX idx_follow_ups_patient ON follow_ups(patient_id, due_date DESC);

CREATE TABLE clinic_closures (
    id TEXT PRIMARY KEY NOT NULL,
    closure_date TEXT NOT NULL,
    reason TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id)
);

CREATE UNIQUE INDEX idx_clinic_closures_date ON clinic_closures(closure_date);

CREATE TABLE doctor_leave (
    id TEXT PRIMARY KEY NOT NULL,
    doctor_id TEXT NOT NULL REFERENCES users(id),
    leave_date TEXT NOT NULL,
    reason TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id)
);

CREATE UNIQUE INDEX idx_doctor_leave_unique ON doctor_leave(doctor_id, leave_date);

CREATE TABLE reminder_jobs (
    id TEXT PRIMARY KEY NOT NULL,
    source_type TEXT NOT NULL CHECK (source_type IN ('appointment', 'follow_up')),
    source_id TEXT NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    doctor_id TEXT REFERENCES users(id),
    due_at TEXT NOT NULL,
    channel TEXT NOT NULL DEFAULT 'whatsapp_manual' CHECK (channel = 'whatsapp_manual'),
    status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'prepared', 'cancelled', 'expired')),
    message_hint TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    resolved_at TEXT,
    resolved_by TEXT REFERENCES users(id)
);

CREATE INDEX idx_reminder_jobs_status ON reminder_jobs(status, due_at);
CREATE UNIQUE INDEX idx_reminder_jobs_source ON reminder_jobs(source_type, source_id, channel);

INSERT INTO settings (key, value, updated_at, updated_by) VALUES
    ('reminders.appointmentHoursBefore', '24', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL),
    ('reminders.followUpEnabled', '1', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL)
ON CONFLICT(key) DO NOTHING;

UPDATE app_meta
SET value = '4', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
