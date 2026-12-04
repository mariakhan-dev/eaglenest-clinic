# P0-8 — Clean Windows Installer / Signed Update: Plan

Status: **in progress (host technical PASS, clean-VM pending)** — 2026-12-04
Proof workspace: `proofs/p0-8-installer-updater`
Evidence: `docs/phase-0-evidence/P0-8-windows-installer-update/`

## Goal

Prove the real Windows install/update path for EagleNest: signed NSIS installer,
signed static `latest.json` update metadata, `tauri-plugin-updater` verification,
mandatory pre-update verified backup, install guards that never interrupt clinical
work, and clean-VM install/update/health-check evidence.

This proof builds on P0-5 (verified backup), P0-6 (signed license concepts), and
P0-7 (signature/version/endpoint verification primitives), but P0-8 must exercise
the **real Tauri updater plugin and installer artifacts**.

## Acceptance criteria

- Clean Windows 10/11 VM install succeeds from signed NSIS installer.
- App detects newer signed update from static `latest.json` (HTTPS, exact host in
  production; local static server allowed only for VM proof with documented trust).
- Tampered artifact, tampered metadata version, wrong key, HTTP/lookalike host are
  rejected before install.
- Update is not installed while active consultation/unsaved/finalizing/backup/
  restore/print work is active.
- A **verified pre-update backup** is created before install; install is blocked if
  backup is missing/unverified.
- Update from oldest supported proof version preserves app data and runs migration
  + health checks on first launch.
- Offline/update server failure is non-blocking; local clinical work continues.
- Rollback/failure path leaves prior app/data recoverable (pre-update backup +
  installer/version evidence).

## Proof shape

- `v1.0.0` installed baseline with tiny local SQLite state and schema version.
- `v1.1.0` update artifact + signed `latest.json`.
- UI shows current version, DB state, workflow-state toggles, backup status,
  update check result, and install decision. No auto-install.
- Rust commands: `get_state`, `set_workflow_state`, `create_verified_backup`,
  `check_update`, `install_update_guarded`, `run_health_check`.

## VM matrix (required for PASS)

| VM | OS | Install | Update 1.0.0->1.1.0 | Offline check | Tampered reject | Data preserved | Health check |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VM-A | Windows 10 64-bit | pending | pending | pending | pending | pending | pending |
| VM-B | Windows 11 64-bit | pending | pending | pending | pending | pending | pending |

## Evidence to capture

- `cargo test` / frontend build / `tauri build` logs.
- NSIS installer hashes, updater artifact hashes, `latest.json`, public key.
- VM screenshots: clean install, update available, install blocked by workflow,
  backup required, successful update, health check/migration, tampered rejection.
- Sanitized app logs with correlation IDs.
- `result.md` with pass/fail per VM and per case.

## Blockers

- Clean Windows 10/11 VM access/execution (user/TBD).
- NSIS bundler tooling availability on build machine/VM.
- Production signing keys remain CI/secret-only; proof uses throwaway key.
