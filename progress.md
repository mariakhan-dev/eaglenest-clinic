# Project Progress

Daily log for EagleNest Clinic Management System.

## 2026-12-02

### Status
- Step 1 decisions confirmed by user. Step 2 (Phase 0 technical proofs) started; environment bootstrap in progress.

### Completed
- Read all Markdown specification files in `docs/` (`00-README.md` through `41-build-readiness-and-phase-0-plan.md`).
- Confirmed project baseline: offline-first Windows clinic desktop app for individual doctors/small-medium clinics; V1 single workstation with local SQLite on same machine.
- Confirmed locked stack/architecture direction: Tauri 2 + React/TypeScript + Rust application services + SQLite/SQLx; Rust owns authorization, validation, transactions, audit, money, snapshots, and settings rules.
- Confirmed key product constraints: no hard-coded clinic-varying data, atomic/idempotent critical writes, integer minor-unit money, immutable finalized/posted snapshots with amendment/reversal, append-only audit, least-privilege Tauri, verified backups, signed time-only licensing, signed updates, manual-only WhatsApp via approved `wa.me` opener.
- Created/verified Phase 0 execution plan: `docs/41-build-readiness-and-phase-0-plan.md`.
- Created Phase 0 execution tracker: `docs/42-phase-0-tracker.md`.
- Created Phase 0 evidence scaffold: `docs/phase-0-evidence/README.md` and P0-1..P0-8 subfolders.
- User confirmed Step 1 decisions: Windows 10/11 64-bit; Vite+React+TS; A4+80mm thermal; 14-day trial/7-day grace/expired view-backup-export-renew only; English+Urdu baseline, Asia/Karachi, PKR, DD/MM/YYYY, 12h, +92; local backup default + completed closed packages only to synced folder; Stable updates default/beta optional/offline-safe; inventory deferred post-MVP; separate license/update signing keys with encrypted recovery (named custodian pending).

### Decisions / Open Items
- D-010 named key custodian still pending (policy confirmed).
- Exact pilot printer models/drivers pending.
- Clean Windows VM test matrix pending for P0-3/4/7/8.

### Environment Bootstrap
- Node v24.14.1, npm 11.11.0, Git 2.53.0 present.
- rustup 1.29.3 installed.
- rustc 1.100.1 and cargo 1.100.1 installed with `stable-x86_64-pc-windows-msvc` default, minimal profile.
- Fixed failed/partial rustup install by removing broken toolchain directory and reinstalling with retries.
- MSVC Build Tools first install attempt failed with exit 1602 because the UAC prompt was not approved (`dd_vs_BuildTools_decompression_log.txt` confirms "User may have declined UAC prompt").
- Retried Build Tools install through an elevated PowerShell process; first elevated retry used an unquoted script path and failed before running.
- Relaunched with a quoted temp script path; UAC approved.
- Visual Studio Build Tools 2022 base installed (`17.14.37906.3`) but VCTools components incomplete due internet failures (MSVC `cl.exe`/Windows SDK missing). Internet restored; resumed repair/modify with `vs_installer.exe` (elevated). Exit 87 first because `--wait` is invalid; exit 1 next because the unquoted install path was parsed as `C:\Program`. Retry with quoted path reached package install but was killed when the 300s shell timeout elapsed. Relaunched detached (no `-Wait`) so the installer can finish independently; monitoring VCTools component completion.
- Rust toolchain verified: rustc/cargo 1.100.1 (`stable-x86_64-pc-windows-msvc`), clippy/rustfmt present.
- Created P0-1 proof result template: `docs/phase-0-evidence/P0-1-tauri-command/result.md`.
- Scaffolded P0-1 proof frontend with Vite + React + TypeScript at `proofs/p0-1-tauri-command`.
- Installed `@tauri-apps/cli` and `@tauri-apps/api`; ran `tauri init` to create `src-tauri/`.
- Implemented P0-1 typed command proof: `SubmitProofRequest`/`SubmitProofResponse`/`CommandError` DTOs (schema v1), `submit_proof` command, validation field map, idempotent replay by request id, and three Rust unit tests.
- Implemented proof UI: valid request, invalid request, replay, and denied-capability probe; renders safe error + correlation ID.
- `npm run build` (tsc + Vite) passes for the proof app.
- Started `cargo fetch` for the proof crate in background.
- VS installer now downloading normally (Windows SDK MSIs + MSVC ASAN/tools); SHA256 verification passing for re-downloaded packages. `Windows Kits\10` partially created. No new UAC prompt needed (installer already elevated).
- MSVC compiler + linker + libs now installed (`cl.exe`, `link.exe` present). Windows SDK still downloading.
- User is sleeping; left a long-running background monitor that resumes work automatically when `cl.exe` + `Windows Kits\10\Include` + `Lib` are all present and installer processes exit.
- Prepared P0-2 proof plan: `docs/phase-0-evidence/P0-2-sqlite-wal/plan.md`.
- Toolchain complete at 2026-12-04 01:35: `cl.exe`, `link.exe`, MSVC libs, Windows SDK 10.0.26100 (Include + Lib) all present.
- Launched P0-1 native evidence capture: `scripts/run-p0-1-proof.ps1` (`cargo test` + native build + frontend build, logs to `docs/phase-0-evidence/P0-1-tauri-command/`).
- Second `cargo test` run failed E0255; root-caused to Tauri's `#[macro_export]` + `pub use` colliding when a `pub` command is at the crate root with rustc 1.100.1. Fixed by moving `submit_proof` into `mod commands` and registering `commands::submit_proof` (edition 2021).
- **P0-1 PASSED** (2026-12-04): 3/3 Rust tests pass; native build + frontend build pass; native window invoked valid request, validation error, idempotent replay, and capability-denial probe. Evidence in `docs/phase-0-evidence/P0-1-tauri-command/` (`runtime/p0-1-window.png`, `runtime/app.stderr.log`, `runtime/ui-text.txt`).
- Note: debug Tauri builds load `devUrl`, so the native capture ran against the Vite dev server; screenshot and UI text confirm runtime `Tauri (native window)`.
- **P0-2 PASSED** (2026-12-04): SQLx 0.9.1 + SQLite; 5/5 tests pass (migrations, WAL, FK ON, busy timeout, integrity, persistence, checksum rejection, synced/UNC path rejection). `inspect.log` shows `journal_mode=wal`, `foreign_keys=1`, `busy_timeout=5000`, `integrity_check=ok`, migration rows v1/v2, WAL 78,312 â†’ 0 bytes after checkpoint, data survives reopen. Evidence: `docs/phase-0-evidence/P0-2-sqlite-wal/`.
- **P0-3 technical PASS** (2026-12-04): HTML+print-CSS document templates with embedded OFL Noto Nastaliq Urdu + Noto Naskh Arabic rendered through Chromium print (Edge headless harness). A4 prescription + A5 invoice: 1 page each, fonts embedded (`/FontFile`, Type0/Identity-H), Urdu codepoints present in ToUnicode with 0 `U+FFFD`, OCR confirms English content, normalized rerun hashes identical. Clinic visual sign-off pending. Evidence: `docs/phase-0-evidence/P0-3-unicode-pdf/`.

### Next Planned
- P0-4 WhatsApp `wa.me` opener allowlist proof.
- P0-5 verified live backup, P0-6 signed license, P0-7 signed updater, P0-8 clean installer/update.
- Clean Windows VM matrix still needed for P0-3/4/7/8 VM evidence.
## 2026-12-04

### Status
- Phase 0 proofs continuing autonomously while user is asleep. P0-1..P0-5 previously passed; P0-6 and P0-7 now have technical PASS evidence; P0-4 rebuilt and recaptured after fixing a native runtime script collision.

### Completed (this session)
- **P0-6 Signed license verification PASS (technical)**: 11/11 Rust tests pass; generator + app-side verifier produce active/grace/expired/not-yet-valid/clock-rollback/tampered cases; key-absence.txt shows private key marker ABSENT in app binary and PRESENT in generator (positive control). Evidence: docs/phase-0-evidence/P0-6-signed-license/.
- **P0-7 Signed Tauri updater verification PASS (technical)**: 6/6 unit tests + 18/18 inspection cases pass. Covers static latest.json, real Tauri base64 Minisign signature verification, signed ersion:1.1.0 binding, tampered artifact/version/signature, wrong key, malformed signature, missing signed version policy, HTTPS/exact-host/lookalike rejection, stable default/beta optional, non-blocking offline outcome, and install guards (active consultation/unsaved/finalizing/backup/restore/print blocked; verified pre-update backup required). Throwaway private key destroyed (private_key_destroyed=True); app binary key-marker ABSENT. Evidence: docs/phase-0-evidence/P0-7-signed-updater/.
- **P0-4 WhatsApp opener allowlist PASS (technical, host VM pending)**: 7/7 Rust tests pass. Fixed native proof page issues found during capture: corrupted UTF-8/emoji from PowerShell split, stale embedded frontend, and SyntaxError: Identifier 'isTauri' has already been declared caused by Tauri global; rebuilt with inlined scoped script and cleared WebView2 cache. Native UI now shows 7/7 PASS including Urdu message prepare, invalid phone, javascript/file/arbitrary/lookalike URL rejection, opener capability denial for https://example.com/, and manual approved open with opened:true, markedSent:false. Evidence: docs/phase-0-evidence/P0-4-whatsapp-opener/.

### Decisions / Open Items
- D-010 named key custodian still pending (policy locked).
- Clean Windows VM matrix still required for P0-3/4/7/8 final evidence.
- P0-8 clean installer/update remains; P0-7 proves verification primitives but not the full Tauri updater plugin install path.

### Next Planned
- P0-8: build minimal signed Tauri installer/update proof on a clean VM, exercising 	auri-plugin-updater, pre-update verified backup hook, install guard, and rollback/failed-update safety.
- After Phase 0 exit gate, start Phase 1 scaffold (P1) with Vite+React+TS, Tauri command boundaries, SQLite/SQLx migrations, i18n foundation, and app shell.
- **P0-8 scaffold started**: created proofs/p0-8-installer-updater and docs/phase-0-evidence/P0-8-windows-installer-update scaffolding; drafting minimal Tauri updater proof (signed NSIS, static latest.json, install guards, pre-update verified-backup hook, migration/health check, clean-VM checklist). Full PASS blocked on clean Windows 10/11 VM execution.

### P0-8 installer/updater progress (host, later 2026-12-04)
- Built proofs/p0-8-installer-updater as a self-contained Tauri 2 proof with the official 	auri-plugin-updater and 	auri-plugin-process (no npm frontend build; static dist/index.html + window.__TAURI__.core.invoke).
- Rust owns the install guard: active consultation, unsaved changes, finalizing, backup, restore, and print states all block install; a verified pre-update backup (PRAGMA integrity_check = ok) is mandatory.
- Added startup endpoint policy guard (https://updates.eaglenest.example/stable/latest.json or /beta/ only; exact host, no port/userinfo/fragment) plus negative tests.
- cargo test: 5/5 pass (guard matrix, endpoint policy, blocked outcome, verified backup + restore smoke).
- Native runtime evidence captured through CDP in the real Tauri window: initial INSTALL_BLOCKED_NO_BACKUP, INSTALL_BLOCKED_ACTIVE_CONSULTATION, verified backup created, still blocked while active, INSTALL_ALLOWED when idle + backed up, offline update check returned a non-blocking error, and guarded install did not install anything (same network error). No stderr, no CDP exceptions.
- Evidence: docs/phase-0-evidence/P0-8-windows-installer-update/runtime/ (screenshot, ui-text.txt,
untime-results.json, pp.*.log, cdp-events.json).
- Real signed NSIS installer + updater artifact build started with a throwaway key (destroyed after run); result/hashes pending. Clean Windows 10/11 VM matrix still required for P0-8 PASS.

### P0-8 signed bundle + verifier (host, 2026-12-04)
- Real signed NSIS packaging succeeded: 	auri build produced EagleNest P0-8 Proof_1.0.0_x64-setup.exe (3.91 MiB) + updater .sig with the official bundler/NSIS toolchain.
- Built a coherent pair with one throwaway key: v1.0.0 installer + v1.1.0 installer/signature + static latest.json (percent-encoded URL). Source version restored to 1.0.0; private key destroyed.
  - v1.0.0 exe SHA-256: 28004c165fd8a921602a21d4b546f56388d3d8dba4198b098d38250c8b123c3c
  - v1.1.0 exe SHA-256: c732e0bb5fff1cb3aebcf42dbf5897b8cf792ebd6e9fe1bc9605b79fd78b7f47
- Independent P0-7 verifier against the real v1.1.0 installer: **16/16 PASS**, including valid signature + ersion:1.1.0 binding, tampered artifact, tampered metadata version, wrong key, malformed signature, HTTP/lookalike host rejection, offline non-blocking, and install guards.
- cargo fmt --check clean; cargo clippy --all-targets -- -D warnings clean; cargo test 5/5 pass.
- Added scripts/build-p0-8-update-pair.ps1, scripts/make-p0-8-latest-json.ps1, scripts/capture-p0-8-runtime.ps1, and docs/phase-0-evidence/P0-8-windows-installer-update/runbook.md.
- Remaining for P0-8 PASS: clean Windows 10/11 VM install + actual plugin download/install/relaunch, tamper rejection through the full install path, data/migration preservation, and rollback evidence.

## 2026-12-05

### Phase 1 scaffold CLOSED (host technical gate)

-
npm run build PASS (strict tsc + Vite, Urdu fonts emitted),
pm test PASS 20/20, oxlint PASS.
- cargo test PASS 11/11, cargo fmt --check PASS, cargo clippy --all-targets -- -D warnings PASS.
- Real Tauri debug window captured: schema 1, 1 migration, integrity ok, WAL, FK on, 5000 ms busy timeout; both bundled Urdu fonts load; filesystem and window-escalation probes denied.
- Forced unsafe DB path shows DATABASE_UNAVAILABLE with correlation id while the shell stays up; no false "database ready" claim.
- Capability manifest: only core:default granted; no fs/shell/http/opener plugins.
- Evidence + exit gate: docs/phase-1-evidence/result.md.
- Next: Phase 2 vertical slice - setup, auth/RBAC, audit, settings, with real UI pages.

### Phase 2 CLOSED (host technical gate)

- Migration `0002_auth_admin.sql`: roles, permissions, role_permissions, users, append-only audit_log, settings, settings_history; 8 roles / 22 permissions seeded; app schema bumped to 2.
- Rust: Argon2id hashing, 5-failure/5-minute lockout, single-role RBAC with owner-implies-all, last-active-owner safeguard, settings history + audit in one transaction, in-memory session with manual/inactivity lock and 15-minute default.
- Commands registered and guarded: setup/login/logout/lock/unlock/session/change-password, users/roles CRUD-lite, audit list, clinic/security settings, dashboard summary.
- React pages wired to real commands: first-run setup, login, lock screen, dashboard, Users & roles, Audit log, Clinic settings; EN/UR with RTL, permission-gated nav, 30-second session poll.
- Frontend PASS: typecheck, oxlint, build, 31/31 Vitest tests across 8 files (App flows + Users/Audit/Settings pages).
- Rust PASS: 28/28 tests, cargo fmt --check, clippy -D warnings.
- Native runtime evidence (fresh DB through the real Tauri window): one-time setup, schema 2, 8 roles, login/lock/unlock/logout, wrong-password audit rows, Urdu RTL, both fonts, all six screens captured; no CDP exceptions.
- Evidence + exit gate: `docs/44-phase-2-auth-and-admin.md`, `docs/phase-2-evidence/runtime/`.
- Remaining Phase 0 items unchanged: P0-8 clean-VM matrix and D-010 named key custodian.
- Next: Phase 3 patient registry (registration, search/dedup, profile shell) and Phase 4 appointment/queue slice.

### Phase 3 vertical slice (patients / appointments / queue)

- Migration `0003_patients_appointments_queue.sql` (schema 3): patients, alerts, appointments, append-only appointment_events, patient/token sequences, queue defaults.
- Rust: patient registry + alerts/archive, appointment booking/check-in/status transitions/cancel reason/reschedule history, walk-in token allocation per doctor/day; new commands registered and permission-guarded.
- React: Patients, Appointments, Queue pages wired to real commands; EN/UR labels; nav/routes permission-gated.
- Gates: `cargo test --all-targets` 36 pass, fmt/clippy clean; `npm run typecheck/lint/build` pass, `npm test` 9 files/32 pass.
- Native runtime evidence: `docs/phase-3-evidence/runtime/` (setup, dashboard, patients, appointments, queue, queue-after-walkin screenshots + `runtime-results.json` showing P-1001/P-1002, token check-in/walk-in, audit rows; `cdp-events.json` empty).
- Next: appointment reschedule UI/patient edit, then Phase 5 encounter slice; P0-8 VM and D-010 still open.

### Phase 3 gap fixes (patient edit + reschedule UI)
- Added Rust update_patient command/repo/application path (permission patients.create, audit patients.update) and wired it in Tauri.
- Added Patient details Edit form (name/phone/sex/DOB/guardian/address/notes) and Appointments Reschedule action/form wired to existing
eschedule_appointment command.
- Added EN/UR labels and tests (Rust patient update audit test; frontend reschedule flow test). Gates: cargo test/fmt/clippy + npm typecheck/lint/test/build pass.

### Phase 4 vertical slice (follow-ups / schedules / reminders) - 2026-12-06
- Migration 0004 (schema 4): follow_ups, clinic_closures, doctor_leave, reminder_jobs (manual/local only, whatsapp_manual), reminder settings defaults.
- Rust: follow-up create/list/status transition (restricted), closure/leave add/list, reminder-job creation/cancel/recreate hooks in appointments; appointment booking/reschedule blocked on closure/doctor leave; range query for calendar week view.
- UI: Follow-ups page (create/status/reminder jobs/closures/leave), Appointments day/week toggle, EN/UR labels.
- Gates: cargo test 38 pass, cargo fmt --check pass, cargo clippy -D warnings pass; npm typecheck/lint/build pass; npm test 10 files/33 pass.
- Test timeout fix: Vitest switched to `pool: 'threads'` and `testTimeout: 15000` for this slow Windows environment (fork worker startup/timeouts observed); the two affected page tests also set explicit 15s timeout.
- Native runtime evidence: `docs/phase-4-evidence/runtime/` shows patient edit, appointment reschedule, week view, queue check-in, follow-up creation, closure/leave creation, and audit rows; `cdp-events.json` empty.
- P0-8 Windows Sandbox sanity check reported by user (v1.0.0 install, verified backup, signed update to v1.1.0, data intact, install blocked during active consultation). Screenshots saved by user (not copied into repo in this session). D-010 custodian named by user: Maria Khan (backup custodian: Maria Khan). Printer model: Default Windows printer (configurable). Prescription/invoice sample layouts confirmed correct by user.

### P0-8 Windows Sandbox sanity run (user-reported, 2026-12-06)
- User-copied screenshots added to repo: `docs/phase-0-evidence/P0-8-windows-installer-update/sandbox-run/` (v1.0.0 install, v1.1.0 signed update, data intact / install blocked during active consultation).
- User-reported outcome: v1.0.0 install PASS, verified backup PASS, signed update to v1.1.0 PASS, data intact, install blocked during active consultation.
- Status recorded as: **Windows Sandbox run PASS; accepted per mentor decision (replaces Windows 10/11 VM matrix).**
- P0-8 tracker/result updated to reference sandbox-run evidence; accepted per mentor decision (no Windows 10/11 VM matrix required now).
- Decisions recorded per user: prescription/invoice sample layouts = **Approved by user (2026-12-05/06 confirmation; P0-3 mentor visual review already approved)**. Printer model = Default Windows printer (driver-managed; paper/margins configurable in Settings). D-010 custodian = Maria Khan; backup custodian = Maria Khan. P0-8 Windows Sandbox run accepted per mentor (replaces Windows 10/11 VM matrix).

## Phase 6 â€” Prescriptions & medicine catalog (completed 2026-12-07, pending-commit)
- Delivered: data-driven medicine catalog (Settings), prescription draft linked to finalized encounter, explicit finalize with immutable snapshot + RX number, amendment with reason/new snapshot, print/PDF-ready preview (A4/A5/footer), allergy-text safety warning shown for doctor review (no auto-decision/block), permissions/audit/transactions, EN/UR UI.
- Evidence: docs/phase-6-prescriptions.md, docs/phase-6-evidence/runtime/*, Rust test prescription_draft_finalize_amend_and_print_snapshot.
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (42);
npm run lint PASS (1 pre-existing warning);
pm test PASS (33);
npm run build PASS.
- Deferred: richer clinical safety rules/drug DB, copy-prior-prescription explicit review flow, PDF-engine/font-bundled fidelity hardening, full UI automation evidence for prescription record creation.
## Phase 7 â€” Investigations, documents, referrals (completed 2026-12-08, pending-commit)
- Delivered: data-driven investigation catalog/orders/results with explicit review (manual abnormal flag only, no auto-interpretation), clinical document draft/finalize/amend with snapshot+revision+reason, referrals with status updates, permissions/audit/transactions, dashboard unreviewed-results count, EN/UR UI.
- Evidence: docs/phase-7-investigations-documents.md; Rust integration test investigation_order_result_review_and_document_finalize_are_audited.
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (43);
npm run lint PASS (2 pre-existing warnings);
npm run typecheck PASS;
pm test PASS (33);
npm run build PASS.
- Deferred: attachment file import/checksum workflow, document template rendering/PDF print, richer result structures/ranges, native runtime screenshot capture for this slice.


## Phase 8 - Billing, payments, dues (completed 2026-12-08, pending-commit)
- Delivered: data-driven service catalog, invoice draft/post/void-draft, receipt+allocation (selected invoice or FIFO across posted unpaid invoices), patient balance, integer minor-unit money, permissions/audit/transactions, EN/UR UI.
- Evidence: docs/phase-8-billing-payments.md; Rust integration test invoice_draft_post_payment_allocates_and_balances.
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (44);
npm run lint PASS (2 pre-existing warnings);
npm run typecheck PASS;
pm test PASS (33);
npm run build PASS; cargo build PASS.
- Deferred: discount-approval/tax/price schedules, posted refund/reversal workflows, printable receipt/invoice PDF+WhatsApp template, reconciliation/day-close/advance-ledger UI, native runtime screenshot capture for this slice.


## Phase 9 - Expenses and cash (completed 2026-12-08)
- Delivered: expense categories, posted expenses (void with reason), cash sessions (open/close with expected/counted/variance from opening + cash payments - cash expenses, minor units), permissions/audit/transactions, EN/UR UI.
- Evidence: docs/phase-9-expenses-cash.md; Rust integration test expense_and_cash_session_close_with_variance; native runtime evidence (isolated DB) screenshots+JSON docs/phase-9-evidence/runtime/.
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test PASS (45); npm run lint PASS (3 pre-existing capture-script warnings); npm run typecheck PASS; npm test PASS (33); npm run build PASS; cargo build PASS.
- Next: Phase 10 (WhatsApp reminders, manual send only, no automatic send path) after Phase 9 acceptance.

## Phase 10 - WhatsApp reminders (manual only) (completed 2026-12-09, pending-commit)
- Delivered: reminder queue (follow-up/appointment jobs), WhatsApp templates (EN/UR), manual message prepare/render with strict placeholder handling, wa.me link generation, approved-host-only opener command, manual outcome recording (prepared/opened/manually_sent/skipped/failed), communication log, patient WhatsApp opt-in/opt-out fields, permissions/audit/transactions, EN/UR UI. No automatic sending.
- Evidence: docs/phase-10-whatsapp-reminders.md; docs/phase-10-evidence/runtime/* (isolated DB native runtime capture; manual Open WhatsApp click not automated to avoid opening real external app).
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (46); npm run lint PASS (pre-existing capture-script warnings only); npm run typecheck PASS; npm test PASS (33); npm run build PASS; cargo build PASS.
- UI fixes in same slice: aligned Billing/Expenses/Reminders screens to existing styles, fixed broken separators, formatted money as PKR, clarified Appointments subtitle as clinic-staff workflow, fixed garbled top-bar/lock Urdu strings.
- Next: Phase 12 (reports/printing hardening) completed below. User chose to skip Phase 11 optional inventory for now.

## Phase 12 - Reports, printing, exports (completed 2026-12-09, pending-commit)
- Delivered: real local Reports screen (EN/UR) with date-range filters, operational KPIs + drill-down rows, and permission-gated finance KPIs (posted invoiced/collected/expenses/operational net/outstanding dues) with explicit basis labels. CSV export audited and spreadsheet-safe (escapes leading = + - @) with clinic/range/timezone/generated-at/by metadata. Print hardening: DB-backed invoice/receipt print settings + Settings UI, report print view, printable posted invoice/receipt from Billing. No auto WhatsApp/send path.
- Evidence: docs/phase-12-reports-printing-export.md; docs/phase-12-evidence/runtime/* (isolated DB native runtime capture + exported CSVs + db-proof.json with reports.export audit rows).
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (48); npm run lint PASS (pre-existing capture-script warnings only); npm run typecheck PASS; npm test -- --run PASS (33); npm run build PASS; cargo build PASS.
- Defaults recorded: CSV omits note/description text by default (safer); print-settings read allowed for billing/reports/settings users, update requires settings.manage.
- Next: Phase 13 (Backup, Restore, Disaster Recovery) per plan (Phase 11 inventory skipped by user decision).

## Phase 13 - Licensing, backup/restore, diagnostics, help (in progress)
- Delivered (commits bf04178, da96f55, 5d61a8a, 31cda56, plus local grace/help pass):
  - Backup/restore: local-only destination (rejects UNC/removable-network paths), manual + scheduled backup with retention, sha256 verification, staged restore applied on next start with safety backup, `pre_migration` hook, support bundle (redacted, no patient content).
  - Licensing: installation + device identity, request code, signed-license verify (ed25519, canonical payload, product/installation/device/schema/date checks), 14-day trial, import/status UI, clock-rollback detection, write guard wired into write commands. 7-day grace window for expired signed licenses (writes allowed with renewal warning); expired/invalid still allow view, backup/restore, export, and license import.
  - Diagnostics: `app_health` + `diagnostics_info` (DB/schema/integrity/journal/foreign keys/paths/version) and Settings diagnostics card.
  - Help/demo cleanup: real Help page (EN/UR) covering backup, restore/verify, license request/import, clock change/reissue, manual-only WhatsApp, no demo data, support bundle; Backup nav now opens Settings focused on backup; no demo/sample data generation exists in app.
  - UI/i18n: settings layout stabilization and real Urdu translations (commit 31cda56); grace/blocked license hints localized.
  - UI stabilization (follow-up): fixed corrupted English em dash/ellipsis strings (`Ã¢â‚¬â€`/`Ã¢â‚¬Â¦`) and removed empty-field placeholder clutter; localized machine statuses, payment/expense methods, alert kinds, genders, system roles, backup kinds, and document types in list/detail/print views; Encounters is now a real clickable route and unavailable nav items say "No access" instead of "Phase 3+"; Billing draft rows use separated invoice cards with clear Post/Void actions and a visible Take payment path; Reports adds Today / Last 7 days / Last 30 days / This month quick ranges.
- Evidence: docs/26-licensing-and-license-generator.md (states updated), docs/27-backup-restore-and-data-lifecycle.md, Rust tests license grace/active/mismatch + backup/restore/diagnostics; `docs/phase-13` runtime evidence not yet captured.
- Gates (this pass): cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test PASS (52); npm run lint PASS (pre-existing capture-script warnings only); npm run typecheck PASS; npm test -- --run PASS (33); npm run build PASS.
- UI stabilization gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (52); npm run lint PASS (pre-existing capture-script warnings only); npm run typecheck PASS; npm test -- --run PASS (37, includes new label/i18n regression tests); npm run build PASS.
- Open before Phase 13 exit: manual Tauri EN/UR smoke of settings/license/backup/diagnostics/help and a real restore drill; replace dev `PUBLIC_KEY_B64` with production public key; external generator/Vercel signing endpoint + key custody; capture phase-13 runtime evidence; guided/contextual help beyond the Help page.
- Next: finish Phase 13 smoke/evidence, then Phase 14 (signed online updates) unless deferred.
## Phase 14 - Signed online updates (completed 2026-12-14)
- Delivered: official Tauri updater driven from Rust (`UpdaterExt`; React never calls updater/OS APIs): HTTPS-only endpoint and stable/beta channel settings, manual Check now, background download, mandatory minisign signature + signed-version match, release notes/status/update history, in-memory activity guard, verified `pre_update` backup, install/restart, offline/timeout classified as non-fatal, automatic startup/hourly checks, and audit of settings/install.
- Schema: migration `0013_updates.sql` adds `update_history` (schema 13), registered in the migration runner; update settings reuse `app_settings`; installation requires `updates.install`, management/check/history require `settings.manage` (owner bypasses).
- Safety: tampered/malformed signatures are rejected before install; install refuses while backup/restore/encounter/invoice/payment activity is in flight or when no local backup folder is configured; failures never block clinic work or auto-restart.
- Release: `.github/workflows/release.yml` builds NSIS + updater `.sig` on tags, fails without signing secrets, publishes a draft release with `latest.json`, and records artifact SHA-256. Key generation, custody, recovery, rotation, and hosting are documented in `docs/28-online-updates-packaging-and-release.md`; D-010 updated in `docs/deferred-items.md`.
- Tests: Rust domain signature/HTTPS/channel rules, offline non-fatal status/history, release-note persistence, busy/backup-required install guards, role permission seed, and key/config consistency; Settings UI tests for available release notes and offline recovery.
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (64); npm run lint PASS (2 pre-existing capture-script warnings); npm run typecheck PASS; npm test -- --run PASS (39); npm run build PASS.
- Not covered in this slice: live Tauri click-through on a clean Windows 10/11 VM and update from the oldest supported build; production signing key/release host provisioning (open D-010); browser print dialogs are not activity-tracked (explicit Install confirmation still required); adopted-version startup banner/health record beyond existing diagnostics.
- Next: Phase 15 hardening and release candidate, then Phase 16 pilot after acceptance.

## Phase 15 - Hardening / release candidate (in progress, 2026-12-15)
- Delivered (slice 1, local automated hardening): added CI workflow (`.github/workflows/ci.yml`) for fmt/clippy/tests/typecheck/lint/build plus npm/cargo audit jobs; migration `0014_hardening_indexes.sql` (schema 14) adding report date-expression and recency indexes after hot-query review; ignored high-volume performance harness (`src-tauri/src/perf_tests.rs`, `EAGLENEST_PERF_SCALE`) covering patient search/queue/billing/reports/reminders/audit hot paths against `docs/34` budgets; hardened backup manifest validation (rejects traversal/unsafe names/duplicates/bad checksums/missing db) in verify and staged startup restore with new tests; added keyboard skip link + main landmark accessibility slice with EN/UR text and App test.
- Evidence: `docs/phase-15-hardening.md`; backup/update domain+application tests; perf smoke run at `EAGLENEST_PERF_SCALE=0.005` (debug) within budgets (not full-volume/reference-hardware proof).
- Gates: cargo fmt --check PASS; cargo clippy --all-targets -- -D warnings PASS; cargo test --all-targets PASS (75 passed, 0 failed, 1 ignored perf harness); npm run typecheck PASS; npm run lint PASS (2 pre-existing capture-script warnings); npm test -- --run PASS (40); npm run build PASS.
- D-010 user decision (2026-12-15): Maria (Doctor/Owner) primary custodian and backup custodian; no hosting available, no GitHub releases, manual updates only; production signing key not created and placeholder endpoint/key remain in code until hosting exists.
- Open before Phase 15 exit: full reference-volume perf on agreed Windows hardware + EXPLAIN evidence; printer matrix (A4/A5/thermal); crash/failure injection and migration/restore/update drills; security/privacy pass; dependency audits with network/tooling; qualified clinic UAT sign-off with zero Critical/High; clean Windows 10/11 VM smoke; D-010 online-update acceptance not applicable until real HTTPS hosting/key exists.
- Next: finish remaining Phase 15 drills/UAT, then Phase 16 pilot after acceptance.


