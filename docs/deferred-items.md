# Deferred Items

## Open / blocked (not skipped by choice)
- P0-8 clean Windows 10/11 VM matrix: **Sandbox run PASS on one Windows version; Windows 10/11 matrix pending mentor decision.** User-reported Windows Sandbox sanity run (v1.0.0 install, verified backup, signed update to v1.1.0, data intact, install blocked during active consultation). Screenshots referenced in repo at `docs/phase-0-evidence/P0-8-windows-installer-update/sandbox-run/`. Full clean Windows 10/11 VM matrix/runbook evidence still pending mentor decision.
- D-010 signing/update key custodian: Maria (Doctor/Owner) named as primary custodian; Maria also named as backup custodian. User decision: no website/hosting is available now and GitHub releases will NOT be used, so production update delivery is manual-only for this deployment. No production minisign key has been generated and no private key has been stored in the app/repo. The committed updater key remains a development placeholder only; endpoint base remains placeholder `https://updates.eaglenest.example` until real HTTPS host is provisioned. See `docs/28-online-updates-packaging-and-release.md` for generation, custody, recovery, and rotation when hosting becomes available. DO NOT treat placeholders as release-ready or claim online-update acceptance.

## Product decisions (recorded)
- Printer model: Default Windows printer (driver-managed). Paper/margins configurable in Settings (A4/A5/Thermal80); record a specific clinic printer later only if needed.
- Prescription and invoice sample layouts: **Approved by user** (P0-3 mentor visual review approved 2026-12-05; explicit user confirmation recorded 2026-12-06). Re-review before print rollout if changed.

## Deferred by plan/scope
- Phase 5 Encounter vertical slice (not started in this session).
- Phase 6 Prescriptions vertical slice (not started).
- Phase 7 Investigations/results/documents vertical slice (not started).
- Phase 8 Billing/payments/dues vertical slice (not started).
- Optional inventory (explicitly skipped per instruction).
- Full schedule builder UI (working hours/breaks/slot engine), room/resource scheduling, drag-reorder queue.
- Automated reminder delivery (forbidden before Phase 10; reminder jobs are local/manual only).
- Follow-up linkage to encounter completion (Phase 5+).
- Patient merge/duplicate-review UI, reschedule richer conflict UI.
- Real WhatsApp/credential handling (Phase 10 only; no credentials stored).

## Notes
- No item above is marked PASS unless evidenced. Phase 4 has host technical/runtime evidence in `docs/phase-4-evidence/runtime/`.

## Phase 5 (encounters / consultation) - deferred / gaps
- Full encounter template builder/admin UI with versioned templates is not implemented (thin fixed-section + vitals slice delivered).
- Rich patient alerts/history side panel inside encounter is minimal; diagnosis favorites/procedure catalog/structured problem list deferred.
- Autosave conflict handling is basic error surfacing; dedicated conflict-resolution UI deferred.
- Follow-up linkage stores source_encounter_id in schema but follow-up UI/DTO does not surface it yet.
- Native evidence is host debug build only; clean Windows 10/11 VM + signed installer evidence still pending.

## Phase 6 (2026-12-07)
- Richer clinical safety rules (drug interactions, contraindications, pregnancy/lactation, dosing ranges) — requires vetted data source; current warning is allergy-text match only, doctor-reviewed, never auto-decision.
- Explicit "copy previous prescription" action with mandatory review/confirmation (not built).
- PDF-engine/font-bundled prescription export fidelity (current: HTML preview + browser print, A4/A5 setting).
- Automated native UI evidence script should be hardened to complete a full prescription record in captured DB (backend proven by Rust integration test).

## Phase 7 (2026-12-08)
- Investigation result attachments: metadata fields exist but no managed file import/copy/checksum verification workflow yet.
- Clinical document template placeholders/rendering + print/PDF output not wired (draft/finalize/amend snapshots exist).
- Rich per-test structured result fields/reference ranges/trends not implemented (manual summary only).
- Native runtime screenshot evidence for Phase 7 slice not captured in this pass (backend/integration test covers flow).

## Phase 8 (2026-12-08)
- Discount approval thresholds/override roles, tax profiles, doctor/date/category price schedules, and service applicability rules.
- Posted invoice/payment refund/reversal/cancellation workflows (draft void exists; posted records immutable).
- Printable invoice/receipt PDF and non-sensitive WhatsApp payment/dues message template.
- Reconciliation/day-close reports, accounting ledger, and unapplied-advance ledger UI.
- Native runtime screenshot evidence for Phase 8 slice not captured in this pass (backend/integration test covers flow).


## Phase 9 (Expenses and cash)
- Expense receipt attachments, vendors/cost centers/recurrence, draft expenses, refund/expense linkage to specific invoice beyond cash summary.
- Cash session reopen (requires elevated permission + reason) and manual cash movement lines.
- Financial reports (day/doctor/service/method, aging, ledger, net summary) beyond the cash-session expected/variance summary.
- Printable/exportable reports.

| D-030 | Phase 10 | P1 | WhatsApp open action not clicked in automated runtime evidence (to avoid opening real external app); manual-open verified by approved-host command allowlist and prepared wa.me link | Phase 10 native runtime evidence captured; see docs/phase-10-whatsapp-reminders.md | Manual QA on test machine | Maria Khan | 2026-12-09 | Open |
| D-031 | Phase 10 | P2 | Patient WhatsApp opt-out editor UI, appointment-reminder end-to-end UI flow evidence, delivery/read receipt integration, bulk broadcast, and message gateway integration | Manual-only Phase 10 slice delivered; opt-in columns exist | Future reminder phase | Maria Khan | 2026-12-09 | Open |

## Phase 12 (reports / printing / exports)
| D-032 | Phase 12 | P2 | Invoice/receipt/report print preview not auto-click-captured in headless runtime evidence (avoid print dialog blocking); manual printer/PDF QA still needed on Windows target printer | Runtime evidence captured for report screen/export/settings; print code uses local print window | Phase 13 / QA pass | Maria Khan | 2026-12-09 | Open |
| D-033 | Phase 12 | P2 | CSV export omits note/description text by default (privacy/safety). Add explicit opt-in if clinic needs notes in exports. | Safer default chosen | Future reports hardening | Maria Khan | 2026-12-09 | Open |
| D-034 | Phase 12 | P3 | Add focused Rust integration test for report summary finance totals + permission gating (schema/date/csv tests exist; full report totals not directly asserted). | Gates green; runtime/db evidence captured | Next test pass | Maria Khan | 2026-12-09 | Open |
