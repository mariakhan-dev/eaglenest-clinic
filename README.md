# EagleNest Clinic Management System

Offline-first, Windows 10/11 64-bit clinic management for a single-clinic
practice. Rust/Tauri owns data and rules; React is a presentation layer over
typed commands. The app must remain fully usable without internet.

## Current status

- **Phase 0:** P0-1..P0-7 technical PASS. P0-8 host proof PASS with a real signed
  v1.0.0 -> v1.1.0 pair; the final clean-VM execution is pending.
- **Phase 1:** repository/platform foundation PASS (host technical gate); see
  docs/43-phase-1-foundation.md.
- **Phase 2:** first-run setup, login/lock, users & roles, audit log, clinic
  settings, and a live dashboard PASS (host technical gate); see
  docs/44-phase-2-auth-and-admin.md.
- Patient registration, appointments, and queue are the next vertical slices.

Start with docs/00-README.md and progress.md.

## Stack

| Layer | Choice |
| --- | --- |
| Shell | Tauri 2 |
| Backend | Rust, SQLx 0.9, SQLite (WAL) |
| Frontend | Vite 8 + React 19 + TypeScript 7 |
| Tests | Vitest + Testing Library; Rust cargo test |
| Locale | English + Urdu, Asia/Karachi, PKR, DD/MM/YYYY, 12h, +92 |

## Prerequisites (Windows)

- Node.js 24+ and npm 11+
- Rust stable MSVC toolchain (ustup default stable-x86_64-pc-windows-msvc)
- Visual Studio Build Tools with the Windows SDK
- WebView2 runtime (present on supported Windows 10/11)

## Development

\\\powershell
npm install
npm run tauri dev
\\\

\\\powershell
npm run typecheck
npm run lint
npm test
npm run build
cd src-tauri
cargo test --all-targets
\\\

\\\powershell
cd src-tauri
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
\\\

## Windows installer releases

Signed Windows installer releases are published from tags (*) via GitHub Actions (.github/workflows/release.yml) as draft releases. The release workflow requires updater signing secrets and does not run on normal pushes.
