# Software Requirements Specification

## Functional requirements

### Foundation

- FR-001: Run core workflows without an internet connection.
- FR-002: Initialize a versioned SQLite database and idempotent seed data.
- FR-003: provide first-run setup, owner creation, and optional removable demo data.
- FR-004: enforce authentication, RBAC, session locking, and audit before business operations.

### Patients and visits

- FR-100: create, edit, archive, search, merge, and export patient profiles with permissions.
- FR-101: detect likely duplicates using normalized phone, identity number, name, birth date, and guardian details without auto-merging.
- FR-102: retain a chronological patient timeline of appointments, encounters, prescriptions, investigations, documents, invoices, payments, and audited amendments.
- FR-110: book, reschedule, cancel, or mark no-show for appointments.
- FR-111: register walk-ins and manage a doctor/date-specific queue with configurable token format.
- FR-112: create and track follow-ups.

### Clinical

- FR-200: record configurable vitals and encounter sections.
- FR-201: support draft, finalized, amended, and voided encounter states.
- FR-202: generate prescriptions from a dynamic medicine catalog and templates.
- FR-203: issue dynamic lab/imaging investigation orders and attach results.
- FR-204: create referrals, certificates, and clinical documents from templates.
- FR-205: preserve the exact finalized document snapshot even if catalogs or branding later change.

### Finance and stock

- FR-300: configure services/procedures and prices; generate draft and posted invoices.
- FR-301: receive partial/full/advance payments and maintain an append-only patient ledger.
- FR-302: reverse posted payments/invoices through controlled transactions; never silently rewrite history.
- FR-303: record expenses and cash-closing entries.
- FR-310: optionally manage medicines and consumables through a stock-movement ledger.

### Messaging

- FR-400: manage dynamic WhatsApp templates with validated placeholders.
- FR-401: build reminder queues from appointments, follow-ups, dues, and manually selected recipients.
- FR-402: open WhatsApp with a normalized recipient number and encoded rendered message.
- FR-403: require the user to press Send and manually record sent/skipped/failed status.
- FR-404: support permission-controlled broadcasts with preview, consent/suppression filtering, throttled one-at-a-time processing, and no automatic sending.

### Platform

- FR-500: centralize all configurable application behavior under Settings.
- FR-501: make backup-on-close, scheduled backup, manual backup, restore verification, and retention available.
- FR-502: verify and apply signed time-based device licenses without feature flags.
- FR-503: check, download, verify, and install signed application updates when online.
- FR-504: provide localization-ready strings, branded documents, diagnostics, help, and audit.

## Non-functional requirements

- NFR-001 Reliability: use transactions, foreign keys, idempotency keys, migration backups, checksums, and atomic file replacement.
- NFR-002 Security: least-privilege Tauri capabilities, safe paths, password hashing, sensitive log redaction, and backend authorization.
- NFR-003 Performance: meet budgets in `34-performance-reliability-and-accessibility.md` at representative volume.
- NFR-004 Usability: support keyboard-first frequent workflows, Windows scaling, clear feedback, and recovery-oriented errors.
- NFR-005 Maintainability: strict TypeScript/Rust, modular features, repository interfaces, no raw SQL in commands or UI, and documented migrations.
- NFR-006 Privacy: minimize disclosure in screen previews, exports, WhatsApp messages, logs, backups, and support bundles.
- NFR-007 Portability: avoid OS-specific logic outside infrastructure adapters; Windows is the tested release target.

## Data integrity requirements

- Monetary values use integer minor units; never floating-point money.
- Dates/times are stored canonically and rendered using configured clinic timezone and locale.
- Finalized clinical/financial documents are immutable snapshots; amendments append history.
- Every protected mutation records actor, time, action, target, reason when required, and correlation ID.
- Configuration referenced by historical documents is snapshotted or effective-dated.

## Connectivity behavior

No global “offline error” appears during normal use. Internet is optional and used only for update checks, opening WhatsApp Web links, opt-in diagnostics, or explicitly added future integrations. Each online action has timeout, cancellation, retry, and a non-blocking failure state.
