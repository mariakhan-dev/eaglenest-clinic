-- P0-2 proof schema: patients and visits (FK enforced).
CREATE TABLE patients (
    id TEXT PRIMARY KEY NOT NULL,
    code TEXT NOT NULL UNIQUE,
    full_name TEXT NOT NULL
);

CREATE TABLE visits (
    id TEXT PRIMARY KEY NOT NULL,
    patient_id TEXT NOT NULL REFERENCES patients(id) ON DELETE CASCADE,
    notes TEXT
);
