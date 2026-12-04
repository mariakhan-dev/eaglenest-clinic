# P0-2 - SQLite Migration + WAL Proof

Status: Prepared (waiting on MSVC/Windows SDK to compile proof crate)

## Goal

Prove the local database foundation: ordered migrations, checksum/version
record, foreign keys ON per connection, WAL journal mode, busy timeout, and a
sync policy safe for a single workstation (never on a network/synced share).

## Proposed Proof Crate

`proofs/p0-2-sqlite-wal` (Rust, `sqlx` with the `sqlite` feature, matching the locked stack in `05-technology-stack.md`).

## Expected Schema (proof only)

- `schema_migrations(version INTEGER PRIMARY KEY, name TEXT NOT NULL, checksum TEXT NOT NULL, applied_at TEXT NOT NULL)`
- `patients(id TEXT PRIMARY KEY, code TEXT NOT NULL UNIQUE, full_name TEXT NOT NULL)`
- `visits(id TEXT PRIMARY KEY, patient_id TEXT NOT NULL REFERENCES patients(id), notes TEXT)`

## Acceptance Checks

| Check | Expected |
| --- | --- |
| Fresh DB migrate | All migrations applied in order; versions recorded |
| Restart persist | Reopen DB; data and migration rows intact |
| Re-run migrate | No duplicate rows; already-applied migrations skipped |
| Checksum mismatch | Migration rejected with safe error |
| FK enforcement | Insert visit with unknown patient rejected (`PRAGMA foreign_keys=ON`) |
| Journal mode | `PRAGMA journal_mode` returns `wal` |
| Busy timeout | `PRAGMA busy_timeout` returns configured value |
| Integrity | `PRAGMA integrity_check` returns `ok` |
| Sync policy | DB path rejected if under a known synced/network root (unit test with injected path) |

## Evidence To Capture

- `cargo test` output.
- `PRAGMA journal_mode`, `foreign_keys`, `busy_timeout`, `integrity_check` output.
- `schema_migrations` rows.
- Note on why live DB/WAL must never sit on OneDrive/network shares.
