# P0-8 — Clean Windows Installer / Signed Update: Result

Status: **TECHNICAL PASS on host (2026-12-04)**. **Sandbox run PASS on one Windows version; Windows 10/11 matrix pending mentor decision.**\nClean Windows 10/11 VM matrix evidence is still required before the Phase 0 exit gate can close.

Scope: proof workspace `proofs/p0-8-installer-updater`. No production keys, no
patient data, no production installer.

## What was proven on the host

| Area | Evidence |
| --- | --- |
| Real official updater | `tauri-plugin-updater` 2.14.1 + `tauri-plugin-process` wired into the Tauri app; `check_update` and guarded `install_update` call the real plugin |
| Install guard (Rust) | active consultation / unsaved / finalizing / backup / restore / print all block; `INSTALL_ALLOWED` only when idle + verified backup |
| Verified pre-update backup | SQLite `VACUUM INTO`, `PRAGMA integrity_check = ok`, SHA-256 manifest, restore smoke test |
| Endpoint policy | startup guard requires HTTPS, exact host `updates.eaglenest.example`, no port/userinfo/fragment, `/stable/` or `/beta/latest.json` |
| Non-blocking offline check | native runtime check against the configured endpoint returned a network error without blocking local work |
| No false install | guarded install with no reachable update returned an error and installed nothing |
| Signed NSIS packaging | real `tauri build` produced a 3.91 MiB NSIS installer + updater signature |
| Coherent update pair | v1.0.0 and v1.1.0 built with one throwaway key; v1.1.0 signature binds `version:1.1.0` and verifies against the embedded public key |
| Independent signature check | P0-7 verifier: **16/16 PASS** against the real v1.1.0 artifact |
| Static metadata | `latest.json` with percent-encoded URL and matching signature |

## Tests and checks

- `cargo test`: **5 passed, 0 failed**
  - `allows_only_when_idle_and_backed_up`
  - `blocks_every_unsafe_workflow_state`
  - `backup_verifies_and_is_restorable`
  - `accepts_only_the_documented_https_endpoint`
  - `blocked_install_outcome_never_reports_installed`
- `cargo fmt --check`: clean (`cargo-fmt-check.log`)
- `cargo clippy --all-targets -- -D warnings`: clean (`cargo-clippy.log`)
- P0-7 verifier against `v1.1.0` artifact: **16 passed, 0 failed**
  (`p0-7-verifies-1.1.0.log`), including tampered artifact, tampered metadata
  version, wrong key, malformed signature, HTTP/lookalike host, offline
  non-blocking policy, and install guards.

## Native runtime evidence (host)

Captured from the real Tauri window through a loopback-only DevTools port
(`runtime/`):

1. Initial state: `INSTALL_BLOCKED_NO_BACKUP`.
2. Active consultation: `INSTALL_BLOCKED_ACTIVE_CONSULTATION`.
3. Created verified backup: `verified:true`, `integrity:"ok"`, `recordCount:1`.
4. Still active after backup: still `INSTALL_BLOCKED_ACTIVE_CONSULTATION`.
5. Cleared work: `INSTALL_ALLOWED` with the verified backup attached.
6. Offline check: `error sending request ...` — non-blocking; app stayed usable.
7. Guarded install with no update: same network error; nothing installed.
8. Final state: version 1.0.0, schema 1, records 1, integrity `ok`, backup retained.

No app stderr and no CDP exceptions (`runtime/app.stderr.log`,
`runtime/cdp-events.json`).

## Build artifacts (published evidence copies)

`bundle/`:

| File | SHA-256 |
| --- | --- |
| `v1.0.0/EagleNest P0-8 Proof_1.0.0_x64-setup.exe` | `28004c165fd8a921602a21d4b546f56388d3d8dba4198b098d38250c8b123c3c` |
| `v1.0.0/...exe.sig` | `81ffa5843df5f3e703dfb4d417346c99f59f9460e0d310ad81a1e26704db330a` |
| `v1.1.0/EagleNest P0-8 Proof_1.1.0_x64-setup.exe` | `c732e0bb5fff1cb3aebcf42dbf5897b8cf792ebd6e9fe1bc9605b79fd78b7f47` |
| `v1.1.0/...exe.sig` | `4d01044d84b69f1536a943749a792532e41f2879bbdb54fda4f1efd314d2ddeb` |

- `bundle/latest.json` — static update manifest, version 1.1.0, URL
  `https://updates.eaglenest.example/stable/EagleNest%20P0-8%20Proof_1.1.0_x64-setup.exe`.
- `proof-public-key.txt` — throwaway public key used for this pair.
- Both builds exited 0; logs: `tauri-build-1.0.0.log`, `tauri-build-1.1.0.log`.
- Throwaway private key destroyed (`pair-key-absence.txt`:
  `private_key_destroyed=True`). Production keys remain CI/release-secret only
  (D-010).

## Reproduce

```powershell
cargo test --manifest-path proofs\p0-8-installer-updater\src-tauri\Cargo.toml
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-p0-8-update-pair.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-p0-8-runtime.ps1
```


## Windows Sandbox sanity run (2026-12-06, user-reported)

Status: **Sandbox run PASS on one Windows version; Windows 10/11 matrix pending mentor decision.**

User-reported outcome (single Windows Sandbox run; screenshots copied into repo):
- v1.0.0 installed in Windows Sandbox.
- Verified pre-update backup completed.
- Signed update to v1.1.0 completed.
- Data remained intact after update.
- Install was blocked during an active consultation.

Evidence (repo): `docs/phase-0-evidence/P0-8-windows-installer-update/sandbox-run/`
- `sandbox-run/01-sandbox-install-v1.0.0.png`
- `sandbox-run/02-sandbox-update-to-v1.1.0.png`
- `sandbox-run/03-sandbox-data-intact-install-blocked.png`
- `sandbox-run/README.md`

This does **not** replace the required clean Windows 10/11 VM matrix/runbook evidence.

## Not yet proven (blocks final P0-8 PASS)

- Clean Windows 10 64-bit and Windows 11 64-bit VM install from the NSIS
  installer.
- Actual Tauri updater download/install of v1.1.0 over the local HTTPS proof
  server, relaunch, migration/health check, and data preservation.
- Tamper rejection through the full plugin install path (verifier-level rejection
  is proven).
- Failed-update/rollback behavior and retention of the pre-update backup on a
  clean machine.
- OS-level installer behavior (SmartScreen/unsigned proof binary, passive install
  mode, uninstall/reinstall).

These are covered by `vm-checklist.md` and `runbook.md`. The host evidence is
sufficient to proceed to Phase 1 scaffolding while VM access is arranged.
