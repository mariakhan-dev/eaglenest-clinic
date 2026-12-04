# Build Readiness and Phase 0 Execution Plan

## Purpose

This document is the tracked execution artifact for moving from documentation to implementation. It captures the pre-build decisions, readiness checklist, Phase 0 technical proofs, evidence requirements, and the go/no-go gate required before Phase 1 scaffolding. It implements the delivery discipline in `35-implementation-plan.md` and `38-ai-development-operating-contract.md`.

## Status

| Field | Value |
| --- | --- |
| Status | Draft |
| Created | 2026-12-01 |
| Owner | TBD - product/engineering lead |
| Target | Complete all Phase 0 proofs before Phase 1 repository scaffold |
| Evidence location | `docs/phase-0-evidence/` (create during Phase 0; store only sanitized/non-sensitive artifacts) |

## Inputs

Primary inputs: `00-README.md`, `02-software-requirements-specification.md`, `04-system-architecture.md`, `05-technology-stack.md`, `06-project-structure.md`, `07-database-design.md`, `26-licensing-and-license-generator.md`, `27-backup-restore-and-data-lifecycle.md`, `28-online-updates-packaging-and-release.md`, `29-branding-localization-and-globalization.md`, `31-security-privacy-and-clinical-safety.md`, `33-testing-and-quality-assurance.md`, `35-implementation-plan.md`, `36-acceptance-criteria.md`, `38-ai-development-operating-contract.md`.

## Current Baseline

- Documentation package exists: `docs/00` through `docs/40`.
- No application code, migrations, CI workflow, tests, installers, or release artifacts exist yet.
- The repository is not a git repo at the workspace root as of this plan; repository initialization is part of Phase 1 readiness unless a separate repo root is chosen.
- All implementation must follow the authority order in `00-README.md` and the non-negotiable rules in `38-ai-development-operating-contract.md`.

## Decision Log

Confirm these decisions before or during Phase 0. Record owner, date, decision, and evidence. Do not start dependent implementation while a blocking decision is unresolved.

| ID | Decision | Recommended default / options | Blocks | Owner | Due | Status | Evidence / Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| D-001 | Windows support target | Windows 10/11 64-bit | P0-8, P1 packaging | User | 2026-12-02 | Confirmed | Minimum supported OS: Windows 10/11 64-bit. Clean VM required for P0-8. |
| D-002 | Frontend build base | Vite + React + TypeScript | P1 scaffold | User | 2026-12-02 | Confirmed | No runtime Node server; bundled frontend inside Tauri. |
| D-003 | V1 deployment boundary | Single workstation, local SQLite on same machine | P0-2, P0-5, P1 | TBD | TBD | Locked by spec | Never place live SQLite on network share/synced folder. |
| D-004 | Printer/paper targets | A4 and 80mm thermal receipt (confirm exact printer models during P0/P12) | P0-3, P12 | User | 2026-12-02 | Confirmed (models pending) | Paper targets confirmed: A4 + thermal. Capture pilot printer models/drivers before P12. |
| D-005 | License policy | Time-only: 14-day trial, 7-day grace, expired = view/backup/export/renew only; no feature flags | P0-6, P13 | User | 2026-12-02 | Confirmed | Expiry never deletes/encrypts customer data. Renewal/reissue required. |
| D-006 | Initial locale defaults | English complete + Urdu baseline; Asia/Karachi; PKR; DD/MM/YYYY; 12-hour; +92 | P0-3, P1 i18n | User | 2026-12-02 | Confirmed | Store canonical values; format by locale utilities. Urdu PDF/font proof required in P0-3. |
| D-007 | Backup destination policy | Default local folder after setup; external allowed; completed closed packages only may go to synced folder; backup-on-close enabled after destination setup | P0-5, P13 | User | 2026-12-02 | Confirmed | Live DB/WAL never in synced/network folder. |
| D-008 | Update channel policy | Stable default; beta optional; offline/update failure never blocks local work | P0-7, P14 | User | 2026-12-02 | Confirmed | Signed artifacts and mandatory signature verification only. |
| D-009 | Inventory in MVP | Deferred from MVP (P11 optional post-MVP unless pilot requires) | Roadmap | User | 2026-12-02 | Confirmed | MVP still includes backup, security, licensing, updates, audit. |
| D-010 | Release key custody | Separate license/update signing keys; server/CI-only secrets; encrypted recovery with access control; owner TBD | P0-6, P0-7, P14 | User | 2026-12-02 | Confirmed (owner pending) | Assign named custodian before release; private keys never in app/repo/logs/build artifacts. |

## Build Readiness Checklist

### Repository and Tooling

- [ ] Confirm repository root and initialize git with appropriate `.gitignore`/`.gitattributes`.
- [ ] Create structure per `06-project-structure.md`.
- [ ] Pin Node, Rust, Tauri, and SQLx/migration tool versions; commit lockfiles.
- [ ] Configure strict TypeScript, Rustfmt, Clippy, lint, and format checks.
- [ ] Add CI skeleton for fmt/lint/typecheck/clippy/test/audit/build gates.
- [ ] Define environment profiles: development, test, production.

### Architecture and Security

- [ ] Define `AppState` composition and service registry boundaries.
- [ ] Implement typed error DTO/correlation ID conventions.
- [ ] Establish Tauri capabilities/CSP with least privilege; separate windows/capabilities as needed.
- [ ] Create typed frontend invoke gateway; no raw `invoke` in feature components.
- [ ] Define command adapter pattern: deserialize -> require session -> call one use case -> map safe error.
- [ ] Define redacted structured logging and sensitive-data exclusion rules.
- [ ] Define path safety, attachment validation, and approved URL opener allowlist.

### Data and Domain

- [ ] Confirm SQLite configuration: WAL, foreign keys ON per connection, busy timeout, explicit synchronous policy.
- [ ] Design migration runner, checksum/version tracking, pre-migration backup hook, and integrity checks.
- [ ] Define ID strategy (UUIDv7/ULID), UTC timestamp convention, and clinic timezone display rule.
- [ ] Define money minor-unit types/helpers; prohibit float money.
- [ ] Define state machine enums/transitions for appointment, encounter, document, invoice, reminder, license, update.
- [ ] Define idempotency pattern for repeatable writes.
- [ ] Define snapshot model for finalized clinical/financial/print artifacts.

### UX and Product

- [ ] Establish design tokens and shared primitives per `12-ui-ux-design-system.md`.
- [ ] Define route shell, navigation groups, permission-aware visibility, and lock screen behavior.
- [ ] Define standard UI patterns: page header, data table, entity picker, patient banner, timeline, form section, print preview, confirm dialog.
- [ ] Define all-state matrix for screens/components.
- [ ] Establish i18n key architecture, English baseline, Urdu font/render strategy, and locale formatting utilities.
- [ ] Define draft/autosave/revision conflict UX pattern.

### Quality and Release

- [ ] Set up Rust unit/integration, frontend unit/component, and E2E test harnesses.
- [ ] Prepare fixture strategy: small readable fixtures + high-volume generated fixtures; fictional clinical data only.
- [ ] Plan golden-document tests for PDF/print snapshots.
- [ ] Plan failure injection: crash, disk full, DB busy, corrupted backup, invalid signature, offline, printer missing.
- [ ] Prepare clean Windows VM checklist for install/update/backup/printer/scaling.
- [ ] Draft release checklist and key custody/recovery process.

## Phase 0 Technical Proof Matrix

Run proofs in an isolated proof workspace or spike branch. Do not treat spike code as production implementation unless it is reviewed and brought up to full project standards. Every proof must capture evidence.

| ID | Proof | Scope | Pass criteria | Required evidence | Owner | Status | Blocks |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P0-1 | Tauri 2 typed command/DTO | Minimal Tauri 2 app with typed invoke gateway, versioned DTO, safe error DTO, correlation ID. | UI invokes Rust command; invalid input returns field-safe error; no SQL/path/secret leakage; capability denial is explicit. | Test output, screenshot/log snippet, error DTO sample. | TBD | Open | P1 |
| P0-2 | SQLite migration + WAL | Migration runner, ordered migrations, checksum/version record, FK ON per connection, WAL, busy timeout, sync policy. | Fresh DB migrates; restart persists; FK violation rejected; migration rerun is idempotent/safe; version recorded. | Migration tests, DB inspection notes, integrity check result. | TBD | Open | P1, all data features |
| P0-3 | Unicode English/Urdu PDF | Generate sample prescription/invoice with embedded Unicode font, mixed English/Urdu text, wrapping, A4/A5 target. | No missing glyphs/tofu; readable at target paper sizes; mixed-script layout acceptable for clinic review; output reproducible. | Golden PDFs, font/license notes, visual review checklist. | TBD | Open | P6, P7, P12 |
| P0-4 | WhatsApp opener allowlist | Build normalized `wa.me` URL; open through Tauri opener; reject non-approved hosts/schemes. | Approved WhatsApp HTTPS URL opens; `file:`, `javascript:`, arbitrary HTTPS hosts rejected; offline/open failure is recoverable and never marked sent. | Unit tests, capability config, manual VM result. | TBD | Open | P10 |
| P0-5 | Verified live backup | SQLite backup API/checkpoint-aware snapshot, staged attachments/manifest/checksums, close-flow simulation. | Backup is consistent and verified; live WAL DB not blindly copied; package includes required manifest/checksums; restore smoke passes. | Backup manifest, verify log, restore smoke report. | TBD | Open | P13, P14, release |
| P0-6 | Signed license verification | Versioned signed payload, public-key verification in app, device/product/date/schema checks; separate generator/signing stub. | Valid license accepted; altered payload/signature, wrong product/device/schema, expired/invalid cases rejected; private key absent from app artifact. | Test vectors, verification tests, key custody note. | TBD | Open | P13, commercial release |
| P0-7 | Signed Tauri updater | Official Tauri updater config, HTTPS endpoint/static metadata, signed artifact, check/download/verify flow. | Update detected when available; tampered/wrong signature rejected; offline/timeout non-blocking; no install during unsafe active workflow. | VM run log, metadata sample, tamper test result. | TBD | Open | P14 |
| P0-8 | Clean Windows installer/update | Build installer/updater artifacts; install on clean VM; update from oldest supported proof version. | Clean install succeeds; update preserves data; relaunch/migration health passes; pre-update backup hook point confirmed. | VM checklist, screenshots/video notes, version matrix. | TBD | Open | P14, P16 |

## Evidence Capture

Store evidence under `docs/phase-0-evidence/` or a dedicated sanitized evidence folder agreed by the team. Do not store secrets, private keys, patient data, license private payloads, or unsanitized logs.

| Evidence type | Required for | Minimum content |
| --- | --- | --- |
| Test report | All proofs | Command run, date, environment, pass/fail summary |
| Manual VM checklist | P0-3, P0-4, P0-7, P0-8 | Windows version, steps, observed result, screenshots/recording reference |
| Golden artifact | P0-3, P0-5, P0-7 | PDF/backup manifest/update metadata; checksums where applicable |
| Security negative test | P0-1, P0-4, P0-6, P0-7 | Tampered/invalid input case and expected rejection |
| Decision record | D-001-D-010 | Owner, date, final value, rationale, impacted docs/code |

## Risks and Blockers

| Risk | Impact | Mitigation | Owner | Status |
| --- | --- | --- | --- | --- |
| Urdu/English PDF rendering or font licensing is unsuitable | Blocks prescriptions/documents/reports quality | Evaluate embedded Unicode fonts early; keep golden PDFs and license notes | TBD | Open |
| Tauri updater/signing/key recovery misunderstood | Blocks trusted updates or strands installed clients | Use official Tauri updater only; document key custody/recovery before release | TBD | Open |
| SQLite backup implemented as unsafe file copy | Data loss/corruption risk | Use SQLite backup API/checkpoint-aware snapshot; verify and restore-smoke every backup | TBD | Open |
| WhatsApp flow drifts into automation/delivery claims | Privacy/compliance/product-truth risk | Enforce manual-send only, opener allowlist, explicit manual status labels | TBD | Open |
| License private key handling is unsafe | Catastrophic trust compromise | Separate signing service, server-only secrets, audit, no key in app/repo | TBD | Open |
| Scope expands before P0 exit | Delays foundation and hides blockers | No Phase 1 scaffold/start-feature work until P0 go/no-go passes | TBD | Open |

## Phase 0 Exit Gate

Phase 0 is complete only when:

- [ ] All D-001-D-010 decisions are resolved or explicitly accepted as non-blocking with owner and date.
- [ ] P0-1 through P0-8 pass with evidence captured.
- [ ] No unresolved Critical/High architecture blocker remains.
- [ ] Security negatives pass: capability denial, URL allowlist rejection, invalid license rejection, tampered update rejection.
- [ ] Backup proof includes verification and restore smoke test.
- [ ] Clean Windows VM evidence exists for installer/update and key platform flows.
- [ ] Documentation is updated for any decision that changes requirements, architecture, or acceptance criteria.

**Go/No-Go rule:** Do not begin Phase 1 scaffold as production implementation until this exit gate passes. If a proof fails, log the blocker, assess impact on architecture/docs, and resolve before proceeding.

## Handoff to Phase 1

Phase 1 may start after the exit gate passes. The Phase 1 kickoff package must include:

- Finalized decision log entries for blocking items.
- Phase 0 evidence links and pass/fail summary.
- Confirmed stack versions and Windows test VM matrix.
- Key custody plan for updater and license signing keys.
- Initial repository scaffold blueprint aligned with `06-project-structure.md`.
- Updated traceability entries if this plan or decisions introduced new tracked artifacts.

## Change Control

Any change to this plan that affects scope, security, licensing, backup/restore, updates, offline behavior, or clinical/financial invariants must be recorded here and reflected in impacted docs and traceability in the same change set.