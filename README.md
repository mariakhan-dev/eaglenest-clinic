# EagleNest Clinic Management System

Offline-first, Windows 10/11 64-bit clinic management for a single-clinic
practice. Rust/Tauri owns data and rules; React is a presentation layer over
typed commands. The app must remain fully usable without internet.

## Current status

- **Phase 0:** P0-1..P0-7 technical PASS. P0-8 host proof PASS with a real signed
  v1.0.0 -> v1.1.0 pair; the final clean-VM execution is pending.
- **Phase 1:** repository/platform foundation PASS (host technical gate); see
  `docs/43-phase-1-foundation.md`.
- **Phase 2:** first-run setup, login/lock, users & roles, audit log, clinic
  settings, and a live dashboard PASS (host technical gate); see
  `docs/44-phase-2-auth-and-admin.md`.
- Patient registration, appointments, and queue are the next vertical slices.

Start with `docs/00-README.md` and `progress.md`.

## Stack

| Layer | Choice |
| --- | --- |
| Shell | Tauri 2 |
| Backend | Rust, SQLx 0.9, SQLite (WAL) |
| Frontend | Vite 8 + React 19 + TypeScript 7 |
| Tests | Vitest + Testing Library; Rust `cargo test` |
| Locale | English + Urdu, `Asia/Karachi`, `PKR`, `DD/MM/YYYY`, 12h, `+92` |

## Prerequisites (Windows)

- Node.js 24+ and npm 11+
- Rust stable MSVC toolchain (`rustup default stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools with the Windows SDK
- WebView2 runtime (present on supported Windows 10/11)

## Development

```powershell
npm install
npm run dev          # Vite only (UI shell, commands will fail outside Tauri)
npm run tauri dev    # full desktop app
```

Checks:

```powershell
npm run typecheck
npm run lint
npm test
cargo fmt --manifest-path src-tauri\Cargo.toml -- --check
cargo clippy --manifest-path src-tauri\Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri\Cargo.toml
```

Build a local installer (unsigned local build; release signing is separate):

```powershell
npm run tauri build
```

## Architecture

```text
src/                  React shell, features, typed gateway, i18n
src-tauri/src/
  commands/           Tauri boundary + safe error DTO
  application/        use cases and wire DTOs
  domain/             pure rules, clock/id abstractions
  repositories/       SQL adapters (business modules arrive later)
  infrastructure/     SQLite, migrations, redacted logging
src-tauri/migrations/ ordered, checksummed SQL migrations
```

Rules that must not be broken:

- Money is stored and computed in integer minor units (paisa).
- Finalized/posted records are immutable; corrections are new records.
- Audit is append-only.
- Critical writes are atomic and idempotent.
- The live DB never sits on a network share or cloud-synced folder.
- Commands never return SQL, file paths, secrets, or raw internal errors.
- WhatsApp is manual-only: prepare, user confirms, record the outcome.
- Clinic-varying values come from settings, never hard-coded logic.
- Production signing private keys live in CI/release secrets only (D-010).

## Evidence

- Phase 0: `docs/phase-0-evidence/`
- Phase 1: `docs/phase-1-evidence/`
- Decisions/tracker: `docs/41-build-readiness-and-phase-0-plan.md`,
  `docs/42-phase-0-tracker.md`, `progress.md`

Do not commit patient data, databases, logs, or private keys.
