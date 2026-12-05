-- Phase 3: patient registry, appointments, and the waiting queue.
--
-- Invariants:
--   * patient numbers and queue tokens are allocated inside the same
--     transaction as the row that consumes them, so a failure never burns a
--     number silently;
--   * appointment history is append-only; reschedules and cancellations add
--     events instead of overwriting the original timing;
--   * clinic-varying values (default duration, token prefix) live in settings.

CREATE TABLE patients (
    id TEXT PRIMARY KEY NOT NULL,
    patient_number TEXT NOT NULL UNIQUE CHECK (length(patient_number) > 0),
    full_name TEXT NOT NULL CHECK (length(trim(full_name)) > 0),
    phone TEXT,
    gender TEXT NOT NULL DEFAULT 'unknown'
        CHECK (gender IN ('female', 'male', 'other', 'unknown')),
    date_of_birth TEXT,
    guardian_name TEXT,
    address TEXT,
    notes TEXT NOT NULL DEFAULT '',
    is_archived INTEGER NOT NULL DEFAULT 0 CHECK (is_archived IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    updated_by TEXT REFERENCES users(id)
);

CREATE INDEX idx_patients_name ON patients(full_name);
CREATE INDEX idx_patients_phone ON patients(phone);
CREATE INDEX idx_patients_archived ON patients(is_archived, updated_at DESC);

CREATE TABLE patient_alerts (
    id TEXT PRIMARY KEY NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id) ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK (kind IN ('allergy', 'condition', 'warning')),
    text TEXT NOT NULL CHECK (length(trim(text)) > 0),
    created_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id)
);

CREATE INDEX idx_patient_alerts_patient ON patient_alerts(patient_id, created_at DESC);

CREATE TABLE appointments (
    id TEXT PRIMARY KEY NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id),
    doctor_id TEXT NOT NULL REFERENCES users(id),
    service_date TEXT NOT NULL,
    start_time TEXT NOT NULL,
    duration_minutes INTEGER NOT NULL DEFAULT 15
        CHECK (duration_minutes BETWEEN 5 AND 240),
    appointment_type TEXT NOT NULL DEFAULT 'Consultation',
    reason TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'booked'
        CHECK (status IN (
            'booked', 'waiting', 'called', 'in_consultation',
            'completed', 'no_show', 'cancelled', 'skipped'
        )),
    token_number INTEGER CHECK (token_number IS NULL OR token_number > 0),
    fee_minor INTEGER CHECK (fee_minor IS NULL OR fee_minor >= 0),
    checked_in_at TEXT,
    called_at TEXT,
    started_at TEXT,
    completed_at TEXT,
    cancelled_reason TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    created_by TEXT REFERENCES users(id),
    updated_by TEXT REFERENCES users(id)
);

CREATE INDEX idx_appointments_date ON appointments(service_date, start_time);
CREATE INDEX idx_appointments_patient ON appointments(patient_id, service_date DESC);
CREATE INDEX idx_appointments_doctor ON appointments(doctor_id, service_date, start_time);
CREATE UNIQUE INDEX idx_appointments_token
    ON appointments(doctor_id, service_date, token_number)
    WHERE token_number IS NOT NULL;

CREATE TABLE appointment_events (
    id TEXT PRIMARY KEY NOT NULL,
    appointment_id TEXT NOT NULL REFERENCES appointments(id),
    event_type TEXT NOT NULL,
    from_status TEXT,
    to_status TEXT,
    note TEXT NOT NULL DEFAULT '',
    occurred_at TEXT NOT NULL,
    actor_user_id TEXT,
    actor_name TEXT NOT NULL
);

CREATE INDEX idx_appointment_events_appointment
    ON appointment_events(appointment_id, occurred_at DESC);

CREATE TRIGGER appointment_events_no_update
BEFORE UPDATE ON appointment_events
BEGIN
    SELECT RAISE(ABORT, 'appointment_events is append-only');
END;

CREATE TRIGGER appointment_events_no_delete
BEFORE DELETE ON appointment_events
BEGIN
    SELECT RAISE(ABORT, 'appointment_events is append-only');
END;

-- Sequence tables are updated with the consuming write in one transaction.
CREATE TABLE number_sequences (
    key TEXT PRIMARY KEY NOT NULL,
    prefix TEXT NOT NULL DEFAULT '',
    next_value INTEGER NOT NULL CHECK (next_value > 0)
);

INSERT INTO number_sequences (key, prefix, next_value) VALUES
    ('patients', 'P-', 1001);

CREATE TABLE token_sequences (
    doctor_id TEXT NOT NULL REFERENCES users(id),
    service_date TEXT NOT NULL,
    next_value INTEGER NOT NULL DEFAULT 1 CHECK (next_value > 0),
    PRIMARY KEY (doctor_id, service_date)
);

INSERT INTO settings (key, value, updated_at, updated_by) VALUES
    ('queue.tokenPrefix', 'T-', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL),
    ('appointments.defaultDurationMinutes', '15', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), NULL);

UPDATE app_meta
SET value = '3', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
WHERE key = 'schema';
