# Phase 0 Tracker

Execution tracker for Step 1/Phase 0. Source plan: `41-build-readiness-and-phase-0-plan.md`.

## Step 1 - Decisions & Proof Setup (DONE - pending named key custodian/model details)

| Task | Status | Owner | Notes / Evidence |
| --- | --- | --- | --- |
| Read all spec docs | Done | Agent | Reviewed `docs/00`-`41` on 2026-12-02 |
| Create Phase 0 execution plan | Done | Agent | `docs/41-build-readiness-and-phase-0-plan.md` |
| Create progress log | Done | Agent | `progress.md` |
| Create Phase 0 evidence structure | Done | Agent | `docs/phase-0-evidence/README.md` + P0 subfolders |
| Confirm D-001 Windows support target | Confirmed | User | Windows 10/11 64-bit |
| Confirm D-002 frontend base | Confirmed | User | Vite + React + TypeScript |
| Confirm D-004 printer/paper targets | Confirmed | User | A4 + 80mm thermal; exact printer models pending during P12 |
| Confirm D-005 license trial/grace/expiry | Confirmed | User | 14-day trial, 7-day grace, expired = view/backup/export/renew only |
| Confirm D-006 locale/timezone/currency defaults | Confirmed | User | English + Urdu baseline; Asia/Karachi; PKR; DD/MM/YYYY; 12h; +92 |
| Confirm D-007 backup destination policy | Confirmed | User | Local default; external allowed; completed closed packages only to synced folder |
| Confirm D-008 update channel policy | Confirmed | User | Stable default, beta optional, offline-safe |
| Confirm D-009 inventory in MVP | Confirmed | User | Deferred post-MVP (P11 optional) unless pilot requires |
| Confirm D-010 key custody/recovery | Confirmed (owner pending) | User | Separate license/update signing keys; CI/server-only; encrypted recovery; named custodian TBD |
| Prepare clean Windows VM test matrix | Open | User/TBD | Needed for P0-3/4/7/8 evidence |

## Environment Bootstrap

| Item | Status | Evidence |
| --- | --- | --- |
| Node/npm/git | Done | `docs/phase-0-evidence/environment.md` |
| rustup/rustc/cargo (MSVC, minimal) | Done | rustc 1.100.1, cargo 1.100.1, default `stable-x86_64-pc-windows-msvc` |
| MSVC Build Tools + Windows SDK | Done | `cl.exe` + `link.exe` + MSVC libs + Windows SDK 10.0.26100 (Include/Lib) installed 2026-12-04 01:35 |
| Tauri CLI | Done | `@tauri-apps/cli` 2.13 + `@tauri-apps/api` installed in `proofs/p0-1-tauri-command` |

## Phase 0 Technical Proofs (IN PROGRESS)

| Proof | Status | Blocker | Evidence |
| --- | --- | --- | --- |
| P0-1 Tauri typed command/DTO | Done (PASS 2026-12-04) | None | `proofs/p0-1-tauri-command`, `docs/phase-0-evidence/P0-1-tauri-command/result.md` |
| P0-2 SQLite migration + WAL | Done (PASS 2026-12-04) | None | `proofs/p0-2-sqlite-wal`, `docs/phase-0-evidence/P0-2-sqlite-wal/result.md` |
| P0-3 Unicode English/Urdu PDF | Done (PASS 2026-12-04; mentor visual review approved 2026-12-05) | None | `proofs/p0-3-unicode-pdf`, `docs/phase-0-evidence/P0-3-unicode-pdf/result.md` |
| P0-4 WhatsApp opener allowlist | Done (PASS 2026-12-04, VM pending) | None | `proofs/p0-4-whatsapp-opener`, `docs/phase-0-evidence/P0-4-whatsapp-opener/result.md` |
| P0-5 Verified live backup | Done (PASS 2026-12-04) | None | `proofs/p0-5-verified-backup`, `docs/phase-0-evidence/P0-5-verified-backup/result.md` |
| P0-6 Signed license verification | Done (PASS 2026-12-04) | D-010 named custodian (policy locked) | `proofs/p0-6-signed-license`, `docs/phase-0-evidence/P0-6-signed-license/result.md` |
| P0-7 Signed Tauri updater | Done (PASS 2026-12-04) | D-010 named custodian (policy locked) | `proofs/p0-7-signed-updater`, `docs/phase-0-evidence/P0-7-signed-updater/result.md` |
| P0-8 Clean Windows installer/update | Host technical PASS (signed 1.0.0→1.1.0 pair, 16/16 verifier); clean VM pending | D-001, P0-7 | `proofs/p0-8-installer-updater`, `docs/phase-0-evidence/P0-8-windows-installer-update/result.md` |

## Gate

- [ ] All blocking decisions resolved or explicitly accepted
- [ ] P0-1..P0-8 pass with evidence
- [ ] No unresolved Critical/High architecture blocker
- [ ] Phase 1 scaffold approved to start


## Phase 1 (later)

| Item | Status | Evidence |
| --- | --- | --- |
| Repository/platform foundation | PASS (host technical gate, 2026-12-05) | docs/phase-1-evidence/result.md |
| Phase 2 setup/auth/RBAC/audit slice | PASS (host technical gate, 2026-12-05) | docs/44-phase-2-auth-and-admin.md |

P0-8 clean-VM/Windows 10/11 matrix evidence (mentor decision pending; Sandbox sanity PASS on one Windows version recorded) and the D-010 backup custodian naming remain the only Phase 0
items open.
