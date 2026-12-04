# Phase 1 Evidence

Sanitized evidence for the repository/platform foundation. No patient data,
databases, logs, or keys are stored here.

## Inventory

| Artifact | Proves |
| --- | --- |
| `frontend-build.log` | Strict TypeScript + Vite production build |
| `frontend-test.log` | Vitest + Testing Library suite |
| `oxlint.log` | Frontend lint |
| `cargo-test.log` | SQLite pragmas/migrations, redaction, DTO mapping |
| `cargo-fmt-check.log` | Rust formatting gate |
| `cargo-clippy.log` | Rust lint gate (`-D warnings`) |
| `tauri-debug-build.log` | Native debug build used for runtime capture |
| `runtime/health/` | Live Tauri window: typed `app_health` data from SQLite |
| `runtime/safe-error/` | Forced unsafe DB path: safe global error + correlation id |
| `capability-manifest.txt` | Capability surface: `core:default` only |
| `result.md` | Summary, exit-gate checklist, remaining risks |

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

The DevTools harness is `.cjs` because the root `package.json` is ESM.

The runtime harness uses a loopback-only WebView2 DevTools port and a
debug-only `EAGLENEST_DB_PATH` override to force an unsafe location. Release
builds ignore the override.
