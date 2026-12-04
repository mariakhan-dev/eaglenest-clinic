# Acceptance Criteria

## Product-wide definition of done

A feature is complete only when real data persists through Rust, permissions are backend-enforced, configuration is respected, mutations are transactional/idempotent, audit exists, all UI states work, automated tests pass, help is present, and backup/upgrade compatibility is considered.

## Core workflow acceptance

- Find or create patient, check duplicate candidates, add to queue, start encounter, capture vitals/notes, create prescription/investigations, finalize, bill/receive partial payment, schedule follow-up, prepare WhatsApp reminder, print documents, and view timeline without redundant re-entry.
- Normal flow remains usable without internet.
- Two clicks/retries cannot duplicate a token, encounter finalization, invoice, payment, or message job.

## Dynamic configuration acceptance

An authorized owner can add/edit/archive doctors, specialties, appointment types/durations, schedules, rooms, clinical sections/fields, vitals, medicines/forms/routes/frequencies, investigations, services/prices, reasons, payment methods, expense categories, message/document templates, printers, sequences, branding, locale, and module visibility without code changes.

Historical documents remain unchanged after catalog/settings edits. System invariants cannot be disabled through casual configuration.

## WhatsApp acceptance

Templates preview with validated variables; invalid/shared/missing numbers are surfaced; consent/suppression applies; reminder/broadcast selection is reviewable; WhatsApp opens with correct recipient and encoded text; user must press Send; only explicit user action records manually marked sent; no automatic-send control or delivery claim exists.

## Licensing acceptance

Mobile-accessible private generator issues signed, device-bound, time-only licenses; private key is server-side only; clinic verifies offline; edited/copied/wrong-product/expired licenses fail appropriately; no features are encoded; renewal/reissue works; expiry preserves controlled view/backup/export and all data.

## Backup acceptance

Normal close creates a consistent verified backup when due; scheduled/manual/pre-update/pre-migration triggers work; attachments/settings/templates are included; retention is safe; synced-folder destination contains only closed packages; restore verifies/stages/safety-backs-up/atomically switches; failed restore leaves current data usable.

## Update acceptance

App checks without blocking startup, reports no-internet safely, downloads with progress, rejects wrong signature, waits for safe idle state, creates pre-update backup, installs/relaunches, migrates, and records result. Active consultation/billing cannot be interrupted silently.

## UI acceptance

All screens follow tokens/alignment/typography/control sizes; no decorative inconsistency; all states exist; core workflows are keyboard-usable; 1366×768, 1920×1080, 125%/150% scaling, long text, and Urdu/mixed text are verified; permission-hidden navigation is clean.

## Data/security acceptance

Foreign keys/transactions/migrations pass; finalized/posted records use amendment/reversal; money reconciles; command authorization matrix passes; logs/diagnostics exclude sensitive contents; attachments/path/CSV attacks are rejected; audit is append-only; last-owner guard works.

## Release acceptance

CI is green, audits/build/install/update/restore smoke tests pass, no Critical/High defect remains, UAT is signed by representative owner/receptionist/doctor/accountant roles, and a recovery runbook plus release notes are available.
