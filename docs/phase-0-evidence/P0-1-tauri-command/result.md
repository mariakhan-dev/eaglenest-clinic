# P0-1 - Typed Tauri Command / DTO Proof

Status: Not started

## Goal

Prove that the UI can call a typed Rust command through the Tauri invoke boundary and receive a safe, versioned response/error without leaking SQL, paths, secrets, or raw records.

## Scope

- Minimal Tauri 2 app (proof workspace only).
- One typed command with versioned request/response DTO.
- Safe error DTO: stable code, safe message, optional field errors, retryable flag, correlation ID.
- Capability denial behavior captured.

## Test Cases

| Case | Expected |
| --- | --- |
| Valid request | Success DTO; correlation ID present |
| Invalid input | `VALIDATION` error; field map; no internals |
| Unauthorized/denied capability | Explicit denial; no fallback path |
| Repeated request | Safe/idempotent behavior per command policy |
| Error rendering | UI shows safe message + correlation ID |

## Evidence To Capture

- `cargo test` / command test output.
- Screenshot or terminal log of successful invoke.
- Safe error DTO sample.
- Capability config notes.
- Result summary with pass/fail and blockers.

## Implementation (proof workspace)

Location: `proofs/p0-1-tauri-command`

- Frontend: Vite + React + TypeScript (`src/App.tsx`).
- Native: Tauri 2 + Rust (`src-tauri/src/lib.rs`).
- Contract: `SubmitProofRequest` -> `SubmitProofResponse` (`schemaVersion: 1`).
- Error contract: `CommandError` with `code`, safe `message`, `retryable`, `correlationId`, optional `fieldErrors`.
- Idempotency: repeated `requestId` returns the original record with `replayed: true`.
- Capability probe: UI invokes an ungranted core window command and records the denial string.
- Rust unit tests: valid DTO, validation field map, repeat-id replay.
- Frontend build: `npm run build` passes (tsc + Vite).
- Compatibility note: with rustc 1.100.1, a `pub` `#[tauri::command]` at the crate root hits E0255 (Tauri macro `#[macro_export]` + `pub use` self-import). Workaround: define commands in a module (`mod commands`) and register `commands::submit_proof`. This is also the normal production layout.

## Result

Status: **PASS** (2026-12-04)

### Evidence

| Evidence | File |
| --- | --- |
| Rust unit tests (3 passed) | `cargo-test.log` |
| Native debug build | `cargo-build.log` |
| Frontend build | `npm-build.log` |
| Native window screenshot | `runtime/p0-1-window.png` |
| Runtime invoke log (accepted / validation / replay) | `runtime/app.stderr.log` |
| On-screen text dump (accessibility tree) | `runtime/ui-text.txt` |
| Toolchain versions | `toolchain.txt` |

### Observed results

- Valid request: `accepted: true`, `schemaVersion: 1`, correlation ID present.
- Invalid request: `code: VALIDATION`, safe message, `retryable: false`, field map
  (`patientCode`, `bloodPressure`), correlation ID present.
- Replay same request id: same correlation ID, `replayed: true` (idempotent).
- Capability probe: denied with `window.set_title not allowed. Permissions
  associated with this command: core:window:allow-set-title`.
- Runtime reported: `Tauri (native window)`.

### Compatibility finding

With rustc 1.100.1 + tauri-macros 2.8.0, a `pub` `#[tauri::command]` at the crate
root fails with E0255 because the macro applies `#[macro_export]` and then `pub use`
on the same name. Keeping commands in a module (`mod commands`) and registering
`commands::submit_proof` compiles cleanly and matches the production layout.
Proof crate is on Rust edition 2021.

### Notes / residual

- Screenshot was taken from the debug build while the Vite dev server was running
  (Tauri debug builds load `devUrl`). A standalone release run is optional and can
  be captured later without affecting this proof's result.
- The correlation ID format is proof-local; production will use a standard UUID.
- `SubmitProofRequest` intentionally uses clinic-like fields only to exercise
  typed validation; no real data or storage is involved.

