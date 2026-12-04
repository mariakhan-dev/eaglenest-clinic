# Technology Stack

## Locked stack

| Area | Technology | Rule |
| --- | --- | --- |
| Desktop shell | Tauri 2 | Least-privilege capabilities |
| Frontend | React + TypeScript | Strict mode; statically bundled |
| Build tool | Vite preferred | Use Next.js static export only if the shared EagleNest base already requires it; no runtime Node server |
| Styling | Tailwind CSS + accessible primitives | Central tokens; no one-off visual styling |
| Forms | React Hook Form + Zod | UI validation only; Rust revalidates |
| Async local data | TanStack Query | Typed Tauri wrappers as data source |
| Backend | Rust | Authoritative business/security layer |
| Database | SQLite + SQLx | Embedded, migrations, compile/query checks where practical |
| IDs | UUIDv7/ULID | Generated centrally |
| Money | signed 64-bit minor units | PKR paisa-ready even if UI shows whole rupees |
| Passwords | Argon2id | Parameters versioned and upgradeable |
| Serialization | Serde | Explicit versioned DTOs |
| PDF | Rust-capable PDF pipeline with embedded Unicode font | Verify Urdu and English output early |
| CSV/XLSX | Safe export adapter | Prevent formula injection |
| Updates | Official Tauri updater plugin | HTTPS and mandatory signature verification |
| External URLs | Tauri opener plugin | Narrow allowlist only |
| Logging | Structured rotating logs | Redact clinical/personal secrets |

## Dependency policy

- Pin supported Node, Rust, Tauri, and database migration versions.
- Commit lockfiles.
- Add a dependency only for a clear use case.
- Disable unused default features in Rust crates.
- Review maintainer status, license, security history, native build needs, and bundle impact.
- Run npm and Cargo audits in CI; urgent security updates follow an expedited release path.

## Tauri capabilities

Separate capabilities by application window. The main window receives only the command/plugin permissions it uses. Do not grant broad shell execution, arbitrary filesystem, unrestricted HTTP, or arbitrary URL opening. Only the updater endpoint and approved WhatsApp HTTPS hosts are network/open targets.

## Build profiles

- Development: verbose diagnostics and test fixtures, clearly labeled.
- Test: isolated temporary app data and deterministic clock/ID adapters.
- Production: optimized, no devtools by default, strict CSP, signed installer/update, safe logging.

## Rejected patterns

- Browser localStorage as authoritative business storage.
- SQL in React components or Tauri commands.
- Floating-point monetary calculations.
- SQLite on a shared/synced live path.
- Plaintext passwords, private signing keys, or secrets in the repository.
- JavaScript-only authorization.
- Medical rules hidden in display components.
