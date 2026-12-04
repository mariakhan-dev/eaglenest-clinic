# P0-2 Result — SQLite Migration + WAL

Status: **PASS** — 2026-12-04

## Evidence Summary

`cargo test`: **5 passed, 0 failed** (`cargo-test.log`)

| Test | Covers |
| --- | --- |
| `fresh_db_migrates_wal_fk_timeout_and_integrity` | Ordered migrations, WAL, FK ON, busy timeout, `integrity_check=ok` |
| `data_persists_across_reopen_and_rerun_is_idempotent` | Close/reopen persistence; re-run applies nothing twice |
| `foreign_key_violation_is_rejected` | FK enforcement rejects orphan visit |
| `changed_migration_checksum_is_rejected` | Tampered applied migration rejected |
| `synced_and_network_db_paths_are_rejected` | OneDrive/Dropbox/UNC paths rejected; local ProgramData accepted |

`p0_2_inspect` output (`inspect.log`):

```text
pragma_journal_mode=wal
pragma_foreign_keys=1
pragma_busy_timeout=5000
pragma_integrity_check=ok

--- _sqlx_migrations rows ---
version=1 description=init success=true
version=2 description=visit status success=true

--- files before checkpoint ---
clinic.db-wal exists=true bytes=78312
clinic.db-shm exists=true bytes=32768

--- files after checkpoint ---
clinic.db-wal exists=true bytes=0
clinic.db-shm exists=true bytes=32768

patients_after_reopen=1
sync_policy_onedrive=Err("Database path must not be inside a synced folder (matched 'onedrive').")
sync_policy_unc=Err("Database path must not be a UNC/network share.")
sync_policy_local=Ok(())
```

## Implementation Notes

- Stack matches the locked choice: `sqlx` 0.9.1 with `runtime-tokio` + `sqlite` +
  `migrate`; SQLite is bundled through SQLx's SQLite build.
- Pool is capped at 1 connection for the proof. Production will use a bounded
  writer policy (single writer, WAL readers) rather than this proof setting.
- Pragmas are applied through `SqliteConnectOptions` (`journal_mode=wal`,
  `foreign_keys=on`, `busy_timeout=5000`), so every pooled connection inherits
  them.
- Migrations are ordered SQL files embedded in the binary via SQLx's migrator.
  SQLx records version, description, checksum, and success in
  `_sqlx_migrations`.
- The DB location guard rejects UNC paths and known synced-folder markers.
  Backups may be copied to a synced folder (P0-5); the live DB and its
  WAL/SHM files must stay local.
- `wal_checkpoint(TRUNCATE)` reduced the WAL from ~78 KB to 0 bytes. The
  returned tuple was `(0, 0, 0)` because no frames were pending at the instant
  the pragma executed; the file sizes before/after are the useful signal here.
  Production backup will use the SQLite backup API/checkpoint-aware snapshot
  (P0-5) rather than copying WAL files.

## Residual

- Actual file locking under a second process/OS-level contention is covered by
  the WAL/busy-timeout settings and will be exercised in P0-5 backup and
  failure-injection work (crash/disk-full/DB-busy).
- Demo DB kept at `demo/clinic.db` for inspection only; it contains fictional
  data and is not shipped.

## Verdict

SQLite + WAL + ordered/checksummed migrations + FK enforcement + safe local
path policy are proven. Proceed to P0-4 (WhatsApp opener allowlist).
