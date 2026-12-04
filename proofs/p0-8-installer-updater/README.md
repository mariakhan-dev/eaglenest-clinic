# P0-8 proof workspace

Self-contained Tauri 2 proof for the clean Windows install / signed update gate.

## What it demonstrates

- Real `tauri-plugin-updater` check + guarded install path.
- Install guard in Rust: active consultation, unsaved changes, finalizing,
  backup, restore, and print work all block installation.
- Mandatory verified pre-update backup (`VACUUM INTO`, integrity check, SHA-256).
- Endpoint policy guard for `https://updates.eaglenest.example/stable/latest.json`
  (or `/beta/`).
- No npm frontend build required: `dist/index.html` is static and calls Rust
  commands through `window.__TAURI__.core.invoke`.

## Commands

```powershell
# Unit tests
cargo test --manifest-path src-tauri\Cargo.toml

# Signed NSIS + updater artifact build (throwaway key)
powershell -NoProfile -ExecutionPolicy Bypass -File ..\..\scripts\run-p0-8-build.ps1

# Native runtime evidence (host)
powershell -NoProfile -ExecutionPolicy Bypass -File ..\..\scripts\capture-p0-8-runtime.ps1
```

## Evidence

`docs/phase-0-evidence/P0-8-windows-installer-update/`

- `plan.md`, `result.md`, `vm-checklist.md`
- `cargo-test.log`, `cargo-fmt-check.log`, `cargo-clippy.log`
- `tauri-build.log`, `bundle/` (installer + updater artifact + hashes)
- `runtime/` (native screenshot, UI text, runtime results, logs)

## Notes

- Production signing keys are CI/release-secret only (D-010). This proof uses a
  throwaway key destroyed after each build.
- Full P0-8 PASS requires clean Windows 10/11 VM execution; the host run proves
  the app-side guard, real plugin check, and packaging path only.
