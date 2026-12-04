# Phase 1 Result - Repository and Platform Foundation

Date: 2026-12-05
Status: **PASS** (host technical gate)

## Scope delivered

- Strict TypeScript + Vite + React 19 shell with an error boundary and typed
  invoke gateway; no raw invoke calls outside `src/lib/invoke.ts`.
- Tauri 2 app with `core:default` only, explicit production CSP and a
  dev-only CSP for the Vite preamble.
- SQLite via SQLx 0.9.1: WAL, foreign keys, 5000 ms busy timeout, integrity
  check, embedded ordered migrations, UNC/cloud-synced path rejection.
- `AppState`, UUIDv7 ids, correlation ids, redacted JSON-lines local logging.
- English/Urdu baseline with bundled OFL Noto Nastaliq Urdu + Noto Naskh
  Arabic fonts; `Asia/Karachi`, `PKR`, `DD/MM/YYYY`, 12-hour time, `+92`.
- App shell with planned-module navigation and one live page
  (`Foundation check`) that reads real data from Rust.
- Vitest + Testing Library harness; Rust unit tests; fmt/clippy gates.

## Exit gate

| # | Criterion | Result | Evidence |
| --- | --- | --- | --- |
| 1 | `npm run build` succeeds with strict TypeScript | PASS | `frontend-build.log` (tsc + Vite, fonts emitted) |
| 2 | `npm test` and Rust tests pass | PASS | `frontend-test.log` 5 files / 20 tests; `cargo-test.log` 11/11 |
| 3 | `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass | PASS | `cargo-fmt-check.log`, `cargo-clippy.log` |
| 4 | Tauri window starts and displays live typed Rust data | PASS | `runtime/health/runtime-results.json`, `window.png` |
| 5 | Empty DB migrates and reports `integrity=ok` with WAL | PASS | schema 1, migrations 1, integrity `ok`, journal `wal`, FK on, busy 5000 ms |
| 6 | Unapproved capability is denied | PASS | `fs.read_text_file` and `window.set_always_on_top` both denied; `capability-manifest.txt` shows only `core:default` granted |
| 7 | Forced DB failure gives a safe error with correlation id and no crash | PASS | `runtime/safe-error/` shows `DATABASE_UNAVAILABLE`, correlation id, shell still rendered |

## Runtime capture (real Tauri window)

Healthy start (fresh database, `%APPDATA%\com.eaglenest.clinic\clinic.db`):

```json
{
  "status": "ok",
  "schemaVersion": 1,
  "database": {
    "ready": true,
    "schema": 1,
    "migrationsApplied": 1,
    "integrity": "ok",
    "journalMode": "wal",
    "foreignKeys": true,
    "busyTimeoutMs": 5000
  },
  "fonts": { "nastaliqLoaded": true, "naskhLoaded": true },
  "fsProbeDenied": true,
  "windowProbeDenied": true
}
```

Forced failure (debug-only `EAGLENEST_DB_PATH=\\server\share\clinic.db`):

- command error DTO: `DATABASE_UNAVAILABLE`, retryable, correlation id;
- the shell and navigation remain visible;
- the top bar says "Works without internet" (a product property), never
  "database ready", so a failure is not masked;
- the local log records `database_init_failed` with the unsafe-location reason
  and a redacted correlation id.

The override is compiled out of release builds.

## Test coverage highlights

- Invoke gateway forwards commands and normalizes Rust error payloads; raw
  rejected values never reach the UI (`src/lib/invoke.test.ts`).
- Shell renders live health, switches to Urdu/RTL, and shows the safe error
  state without a false health claim (`src/app/App.test.tsx`).
- SQLite: fresh database migrates with required pragmas, reopen is idempotent,
  network/synced locations are rejected.
- Logging: redacts paths, secrets, emails and phone numbers; keeps ordinary
  diagnostic text.
- Health: non-ok integrity degrades instead of panicking; session id is stable
  across commands in one run.

## Notes and deferred items

- The debug app is built with `npx tauri build --debug --no-bundle`; Phase 1
  does not ship an installer. Installer/update proof is P0-8 (host PASS, clean
  Windows VM matrix still pending).
- Clinic visual sign-off of the shell and Urdu rendering is a human review
  step; the screenshot and font-load checks are in this folder.
- Business modules, authentication, RBAC, and audit are Phase 2 and are not
  part of this gate.
- P0-8 clean-VM execution and the D-010 named key custodian remain open in the
  Phase 0 tracker.

## Reproduce

```powershell
npm install
npm run build
npm test
npm run lint
cargo fmt --manifest-path src-tauri\Cargo.toml -- --check
cargo clippy --manifest-path src-tauri\Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri\Cargo.toml
npx tauri build --debug --no-bundle
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-phase-1-capabilities.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-phase-1-runtime.ps1
```
