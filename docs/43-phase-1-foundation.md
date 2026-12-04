# Phase 1 - Repository and Platform Foundation

Status: **IN PROGRESS** (started 2026-12-04)
Source: `docs/35-implementation-plan.md` Phase 1, `docs/06-project-structure.md`,
`docs/38-ai-development-operating-contract.md`.

## Scope

Create the real production scaffold (not a proof) with:

- Strict TypeScript + Vite + React at the repository root.
- Tauri 2 shell, least-privilege capabilities, explicit CSP (separate dev CSP).
- Typed invoke gateway and safe error DTO shared with Rust.
- SQLite/SQLx pool with WAL, foreign keys, 5s busy timeout, integrity check.
- Ordered embedded migrations with checksum protection.
- `AppState`, local redacted JSON-lines logging, clock and id abstractions.
- English/Urdu baseline, `Asia/Karachi`, `PKR`, `DD/MM/YYYY`, 12-hour time, `+92`.
- App shell with one working route (foundation health) and planned-module nav.
- Vitest + Testing Library harness; Rust unit tests; fmt/clippy/typecheck.

## Exit Criteria

The Phase 1 exit gate is met when:

1. `npm run build` succeeds with strict TypeScript.
2. `npm test` and the Rust test suite pass.
3. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass.
4. The Tauri window starts and displays live data from a typed Rust command.
5. An empty database is created, migrated, and reports `integrity=ok` with WAL.
6. An unapproved capability (filesystem/shell/HTTP/opener) is denied.
7. A forced database failure produces a safe global error with a correlation id
   and does not crash the shell.

## Evidence

Store only sanitized artifacts under `docs/phase-1-evidence/`:

- build/test command logs;
- native window screenshot;
- health response JSON and correlation id;
- denied-capability result;
- safe-error result;
- note of any deferred item.

No patient data, private keys, or signing material.

Debug-only evidence hook: `EAGLENEST_DB_PATH` may override the database path
when `debug_assertions` is on. It is compiled out of release builds; the runtime
capture uses it to force `\\server\share\clinic.db` and verify the safe-error
screen without touching real data.

## Deferred / Not in Phase 1

- First-run setup, authentication, RBAC, audit (Phase 2).
- Business modules, reports, printing templates (later phases).
- Clean-VM installer/update matrix (P0-8 final gate; tracked separately).
- Production signing keys and release pipeline (release phase, D-010).
