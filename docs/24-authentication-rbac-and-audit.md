# Authentication, RBAC, and Audit

## Authentication

Local accounts use unique usernames and Argon2id password hashes. First run creates the owner. Support change password, owner-authorized reset, failed-attempt throttling, account disable, logout, manual lock, and inactivity lock (default 15 minutes, configurable).

Do not implement shared default passwords. PIN unlock may be added only as a separate configured reauthentication method with rate limits and fallback password.

## Default roles

Owner, Administrator, Doctor, Receptionist, Nurse/Assistant, Accountant, Pharmacist/Storekeeper, and Viewer/Auditor are seeded. Clinics may clone/create roles; protected owner safeguards remain fixed.

## Permission groups

Use granular action codes such as `patients.view`, `patients.export`, `appointments.manage`, `queue.manage`, `encounters.create`, `encounters.finalize`, `prescriptions.finalize`, `billing.post`, `payments.receive`, `discount.override`, `expenses.post`, `inventory.adjust`, `messages.broadcast.approve`, `reports.finance`, `settings.manage`, `backup.restore`, `license.manage`, and `updates.install`.

## Scope

Permissions can include scope: own doctor records, assigned clinic, all records. Version 1 may use one clinic but must model the scope cleanly. Financial and sensitive clinical access are never implied by basic patient-list access.

## Safety guards

- Cannot disable/delete the last active owner.
- Cannot remove own critical owner access in the same operation.
- Cannot grant permissions beyond actor authority.
- Sensitive actions require recent reauthentication and/or reason.
- Deactivated users retain historical authorship.

## Audit

Audit successful and failed login, lock/unlock, patient create/merge/archive, sensitive record view/export, clinical finalization/amendment/void, invoices/payments/refunds/discount override, expense/stock adjustment, broadcast approval/manual outcome, role/settings change, backup/restore, license, update, and diagnostics.

Audit entries are append-only and searchable by time, actor, action, target, and outcome. Change summaries are redacted and field-aware; do not duplicate full clinical notes, passwords, private keys, license codes, or WhatsApp message bodies.

## Session behavior

Lock hides all patient content while preserving safe drafts. Logout closes the session and clears in-memory sensitive state. Normal app close performs the configured backup after drafts are safely persisted and before process termination, with bounded timeout/failure feedback.
