# P0-5 — Verified Live Backup Proof

Status: In progress (2026-12-04)

## Goal

Prove a consistent, verifiable backup of a live WAL-mode SQLite database plus
attachments, without copying the live database/WAL files. A completed package
must be publishable to a synced/external destination only after it is fully
staged, hashed, integrity-checked, and atomically renamed. Restore smoke must
confirm the snapshot is usable.

## Approach

- Live DB opened through the P0-2 SQLx setup (`journal_mode=wal`,
  `foreign_keys=on`, `busy_timeout=5000`).
- Snapshot taken with SQLite `VACUUM INTO`, which produces a consistent
  single-file snapshot of a live database without copying `-wal`/`-shm`.
- Package layout:

```text
backup-<unix-seconds>/
  clinic.db
  attachments/<relative files>
  manifest.json
  checksums.sha256
```

- `manifest.json`: schema version, app version, creation time, clinic id,
  database bytes/SHA-256, row counts, attachment inventory (path/bytes/SHA-256).
- `checksums.sha256`: one line per file plus the manifest; used for full-package
  verification.
- Staging directory is created next to the final package (same volume), then
  atomically renamed only after verification passes. A failure removes staging
  and publishes nothing.
- Live DB and WAL/SHM remain in the local data folder. Only the completed
  package may be written to an external/synced destination.

## Acceptance Checks

| Check | Expected |
| --- | --- |
| Consistent snapshot | `VACUUM INTO` produces one DB file; package has no `-wal`/`-shm` |
| Integrity | `PRAGMA integrity_check` on snapshot returns `ok` |
| Data counts | Snapshot counts equal live counts for seeded tables |
| Attachments | All referenced files copied; bytes and SHA-256 recorded |
| Manifest | Valid JSON with schema/app/version/time/clinic/counts/hashes |
| Package checksums | Every file listed; recomputation matches |
| Atomic publish | Package appears only after verification; staging removed/moved |
| Failure injection | Missing attachment aborts packaging; no final package |
| Tamper detection | Modified attachment or DB fails verification |
| Restore smoke | Snapshot opens, migrations are safe, integrity/counts/attachments match |
| Destination policy | Live DB in synced/UNC path rejected; completed package may target synced folder |
| Post-backup usability | Live DB accepts new writes after backup |

## Evidence

- `cargo test` output.
- Demo run output with package path, manifest contents, verification result, and
  restore smoke counts.
- Checksums/manifest captured under `demo/` (fictional data only).

## Out of Scope

- Password-encrypted exported backups and quarterly restore drills (P13/hardening).
- Retention rotation (7 daily/4 weekly/6 monthly) implementation (P13).
- Restore UI and atomic swap of the live data folder (P13); this proof covers
  snapshot usability and verification only.
- Attachments are small fictional files; large-file performance is measured in
  hardening.
