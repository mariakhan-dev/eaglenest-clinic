# Testing and Quality Assurance

## Test pyramid

- Rust unit/property tests: domain calculations, normalization, state machines, permission policy, template rendering, license/backup/update validation.
- Repository/integration tests: migrations, constraints, transactions, concurrency/idempotency, audit, rollback.
- Frontend unit/component tests: forms, tables, permission rendering, drafts, errors, accessibility.
- Contract tests: TypeScript/Rust DTO compatibility and error codes.
- End-to-end tests: complete user workflows in isolated app-data profiles.
- Manual hardware tests: Windows installer/update, printer, scaling, external/synced backup folders, WhatsApp opener.

## Critical workflow tests

Register duplicate candidates; book/reschedule/cancel; allocate queue tokens under repeated click; autosave/recover encounter; finalize/amend prescription; order/result document; post invoice/payment/credit/refund; patient dues; expense/cash close; stock purchase/consume/reverse; reminder/broadcast manual flow; RBAC bypass attempts; backup/restore; license issue/expiry; update/migration/relaunch.

## Failure injection

Terminate app or simulate failure during encounter save, invoice/payment posting, attachment copy, backup, restore, export, update download, update migration, and app close. Test full disk, destination disconnect, corrupted attachment/backup, invalid signature, backward clock, no internet, slow endpoint, printer missing, and database busy.

## Data fixtures

Maintain small readable fixtures and high-volume generated fixtures. Financial/stock expected values are manually defined for core cases. Clinical fixture names/data are fictional. Include Urdu/mixed-script, long names/instructions, approximate age, missing phone, shared guardian phone, DST/timezone boundaries, and archived catalogs.

## Security tests

Authorization for every command, privilege-grant boundaries, session lock, password hash upgrade, SQL injection, path traversal, file content spoofing, CSV formula injection, malicious template variables, arbitrary URL rejection, license/update tampering, support-bundle redaction, and backup restore authorization.

## UI/UX tests

Keyboard-only core flows, focus/error behavior, 1366×768 and high scaling, long translations/RTL, contrast, reduced motion, empty/loading/error/permission states, double-click protection, and dirty-form navigation.

## Quality gates

Formatting, lint, strict type check, Rustfmt/Clippy, unit/integration/component/E2E suite, migration tests, dependency audits, release build, artifact signature verification, clean install, supported-version update, and backup restore must pass. No open Critical/High defect ships.

## Traceability

Each requirement ID maps to use case, migration/table, permission, audit event, test, and acceptance criterion. A UI screenshot is not evidence that a workflow is complete.
