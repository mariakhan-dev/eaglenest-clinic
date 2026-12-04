# Implementation Plan

## Delivery discipline

Build vertical slices. Every phase includes schema/migration, Rust domain/service/repository, Tauri command/DTO, permissions/audit, React UX and states, automated tests, help text, and updated traceability. Do not build all screens first and “connect later.”

## Phase 0 — Decisions and technical proofs

Confirm Windows versions, Vite versus existing Next.js static-export base, single-workstation boundary, printer/paper targets, license trial/grace/expiry behavior, and initial languages. Prototype Tauri command, SQLite migration/WAL, Unicode English/Urdu PDF, WhatsApp `wa.me` opener allowlist, verified live backup, signed license verification, signed Tauri updater, and clean Windows installer/update.

Exit: each risky platform capability works on a clean Windows VM; no architecture blocker is hidden.

## Phase 1 — Repository and platform foundation

Create project structure, strict TypeScript/Rust, lockfiles, CI, Tauri capabilities/CSP, app directories, structured redacted logs, error/correlation model, `AppState`, database pool/config, migration runner, ID/clock abstractions, typed invoke gateway, base design tokens/components, and test harness.

Exit: app installs/starts, invokes typed Rust, migrates empty DB, denies unapproved capability, and displays safe global errors.

## Phase 2 — Setup, settings, authentication, RBAC, audit

Implement resumable first-run setup, clinic/doctor identity, owner creation, typed settings registry/history, dynamic catalog foundation, login/lock/logout/password/reset foundation, roles/permissions/scopes, route/command guards, and append-only audit.

Exit: no business command works without backend authorization; last-owner safeguards and inactivity lock pass tests.

## Phase 3 — Patient management

Implement numbering, registration, search normalization, duplicate candidates, profile/timeline shell, contacts/identifiers/custom fields/tags, allergies/conditions/current medicines, archive/export permission, attachments pipeline, and merge transaction.

Exit: patient records/attachments survive restart/backup and duplicates/merge are safe and auditable.

## Phase 4 — Appointments, queue, and follow-ups

Implement schedules/leave/closures, dynamic types/durations/reasons, calendar/day/week, booking/reschedule/cancel/no-show, walk-in/check-in, atomic token allocation, queue states, doctor list, follow-ups, and reminder job production.

Exit: reception-to-doctor workflow is fast, idempotent, and correct across date/time edge cases.

## Phase 5 — Encounter vertical slice

Implement template builder/versioning, dynamic sections/vitals, draft autosave/revision recovery, patient alerts/history panel, diagnosis/favorites, procedures, explicit finalization/snapshot, amendments/voids, queue completion, and follow-up creation.

Exit: a complete visit can be drafted, recovered, finalized, amended, audited, and re-opened as historical snapshot.

## Phase 6 — Prescriptions

Implement medicine/form/route/frequency/duration catalogs, fast search/favorites, custom entry, reusable templates, builder, allergy context, finalization/amendment, numbering, Unicode print/PDF, and reprint snapshot.

Exit: routine keyboard prescription and mixed Urdu/English output pass qualified clinic review.

## Phase 7 — Investigations, results, and documents

Implement dynamic investigation catalog/orders, result attachments/review states, referrals, certificates/custom documents, placeholder validation, snapshots, amendments, printing/PDF, and dashboard backlog.

Exit: no hard-coded test/document type is required and historical output is stable.

## Phase 8 — Services, billing, payments, and dues

Implement dynamic service/price schedules, invoice drafts/posting, exact totals, discounts/approval, payments/allocations/advances, patient ledger, receipt, cancellation/refund/reversal, and reconciliation reports.

Exit: double-click/failure injection cannot duplicate money; manual fixtures reconcile exactly.

## Phase 9 — Expenses and cash

Implement categories/payees, expense post/void/attachments, cash open/movements/close/reopen controls, operational net labeling, dashboard and reports.

Exit: cash and finance totals drill down and reconcile to append-only events.

## Phase 10 — WhatsApp reminders and broadcasts

Implement template editor/variables, consent/suppression, local reminder scheduler, due queue, preview, number normalization, narrowly scoped opener, explicit manual outcome, broadcast filter/approval/frozen recipients, sequential pause/resume, and truthful reports.

Exit: there is no automatic send path, no credential storage, no clinical disclosure by default, and failed opening cannot be counted as sent.

## Phase 11 — Optional inventory

Implement module toggle, items/units/categories/locations/batches, suppliers/purchases, stock ledger, consumption links, returns/adjustments, low-stock/expiry, and reports. Disabled module leaves data intact and removes navigation.

Exit: movement-derived stock reconciles under returns/reversals and permission tests.

## Phase 12 — Reports, print system, and exports

Build report query services, permission-filtered drill-down, PDF/CSV/XLSX safety, configurable paper/printers, frozen document branding, large background jobs, cache cleanup, and golden-document tests.

Exit: all totals reconcile; old documents render identically after catalog/settings edits.

## Phase 13 — Licensing, backup, diagnostics, help

Implement EagleNest request/import/status workflow, separate Vercel license generator/signing endpoint, trial/grace/expiry, rollback detection/reissue; backup-on-close/schedule/manual/pre-migration, verification/rotation/restore; health screen, redacted support bundle, guided tours/demo cleanup, and contextual help.

Exit: signed license resists editing/copying; verified backup restores all required data; support bundle contains no patient content.

## Phase 14 — Signed online updates

Implement official Tauri updater, endpoint/channel settings, check/download/status/release notes, signed verification, activity guard, pre-update backup, install/restart, migration health, history, and offline/failed recovery. Create CI release workflow and secure key-recovery process.

Exit: clean machine updates from oldest supported version; tampered update is rejected; offline failure never blocks the app.

## Phase 15 — Hardening and release candidate

Run high-volume performance tests, database query review, accessibility/scaling, printer matrix, crash/failure injection, security/privacy threat tests, dependency audits, migration/restore/update drills, and qualified clinic UAT. Resolve every Critical/High issue.

## Phase 16 — Pilot and rollout

Configure clinic catalogs/templates/fees/schedules/users/printers/backups, validate consent/reminder policy, remove demo data, create opening backup, train each role, run a controlled pilot, reconcile daily operations/finance, and monitor locally without patient-data telemetry.

## MVP release boundary

MVP includes Phases 0–10 and platform parts of 12–14. Inventory can follow if the first clinic does not need dispensing/consumables. Do not omit backup, security, licensing, updates, or audit from a commercial release.

## Change control

Every change states user problem, version, affected requirements/modules/tables/transactions/permissions/audit/reports/migrations, offline impact, acceptance tests, and risk. Changes to clinical finalization, finance, licensing, backup/restore, updates, RBAC, or deletion require technical review and updated failure tests.
