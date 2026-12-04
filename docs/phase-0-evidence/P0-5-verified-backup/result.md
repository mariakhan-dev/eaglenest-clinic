# P0-5 — Verified Live Backup: Result

Status: **PASS (technical)** — 2026-12-04
Scope: proof workspace only (`proofs/p0-5-verified-backup`); no production code.

## What was proven

A live WAL-mode SQLite database can be snapshotted with SQLite `VACUUM INTO`
without copying the live `-wal`/`-shm` files, packaged with attachments, hashed,
integrity-checked, atomically published, tamper-detected, restored, and then
continue accepting writes.

## Commands run

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-5-proof.ps1
```

The script runs `cargo test` and the `p0_5_inspect` harness. Raw output:
`cargo-test.log`, `inspect.log`, `toolchain.txt`.

## Test results

`cargo test`: **7 passed, 0 failed**.

| Test | Result |
| --- | --- |
| Verified package with manifest + checksums | PASS |
| Snapshot counts match live; writes continue afterwards | PASS |
| Missing attachment aborts with no published package | PASS |
| Tampered attachment fails verification | PASS |
| Restore smoke opens snapshot and matches counts | PASS |
| Live DB rejects synced/UNC paths (destination may be synced) | PASS |
| Attachment paths cannot escape the package | PASS |

## Demo evidence (`demo/`)

- `demo/live/clinic.db` — live DB; WAL was 115,392 bytes and SHM 32,768 bytes
  before backup.
- `demo/destination/backup-1796333212207/` — completed package.
- Package contains `clinic.db`, attachments, `manifest.json`,
  `checksums.sha256`; **no `clinic.db-wal` or `clinic.db-shm`**.
- Manifest: schema v1, app `0.1.0-proof`, clinic `clinic-proof`,
  counts patients 2 / visits 3, DB SHA-256
  `7192c800fd5b73dbb63c1630b22000b0b91f835bff098fd15d4902b2f6e07cce`,
  attachment hashes recorded.
- `files_verified=4`; re-verification also `4`; `database_ok=true`.
- Restore smoke: integrity ok, counts 2/3, 2 attachments verified.
- Live DB accepted a third patient after backup (`live_patients_after_backup=3`);
  WAL checkpointed to 0 bytes after close.
- No `.staging-*` directory remained; the package appears only after
  verification.

## Checks against the P0-5 acceptance criteria

| Criterion | Evidence |
| --- | --- |
| Consistent snapshot | `VACUUM INTO` snapshot; no WAL/SHM in package |
| Integrity | `PRAGMA integrity_check` = `ok` |
| Counts | Snapshot = live = manifest (2 patients, 3 visits) |
| Attachments | Copied with bytes + SHA-256 |
| Manifest | Valid, versioned JSON |
| Package checksums | Every file listed; recomputation matches |
| Atomic publish | Staging renamed only after verification; none left behind |
| Failure injection | Missing attachment aborted; nothing published |
| Tamper detection | Modified attachment failed checksum verification |
| Restore smoke | Opens, migrations idempotent, integrity/counts/attachments match |
| Destination policy | Live DB in OneDrive/UNC rejected; synced destination allowed |
| Post-backup usability | New patient inserted after backup |

## Limitations / follow-ups

- Restore smoke does not swap the live data folder or exercise rollback; that is
  P13/hardening work.
- Retention rotation, encrypted exports, and quarterly restore drills are out of
  scope for P0-5.
- Large-file timing and low-disk/interrupted-backup behavior belong to
  hardening.
- No clean-VM run yet; the backup path uses standard Windows file APIs and will
  be re-exercised in P0-8/P13.

## Key implementation points

- Live DB path is guarded by the P0-2 `reject_unsafe_db_location` rule.
- Package paths are validated component-by-component (no absolute paths, no
  `..`).
- Verification rejects unlisted files, bad counts, bad integrity, missing
  required entries, and any WAL/SHM sidecar.
- Checksums are SHA-256 over file bytes, with the manifest included.
