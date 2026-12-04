# Security, Privacy, and Clinical Safety

## Threat model

Protect against casual unauthorized workstation access, stolen/copied data files, malicious attachments, unsafe exports, privilege escalation, SQL/path injection, tampered licenses/updates/backups, accidental deletion, audit evasion, and unintended disclosure through messages/logs/screens.

## Controls

- Argon2id passwords, throttled login, session lock, and role/scope enforcement in Rust.
- Least-privilege Tauri capabilities, strict CSP, no arbitrary shell/filesystem/network/opener access.
- Parameterized SQL, foreign keys, transactions, generated paths, file content validation, size limits.
- Signed licenses and mandatory signed updater artifacts using separate keys.
- Verified backups, optional encryption, restore audit, and pre-migration/update snapshots.
- Sensitive-data redaction in logs, diagnostics, toasts, crash pages, and clipboard where practical.
- Export/print/message permissions and explicit recipient/preview confirmation.

## Local data protection

Use OS-protected application directories and restrictive permissions. If full database encryption is adopted, define tested key storage/recovery before claiming protection; never ship a static key. At minimum protect credentials/secrets and offer encrypted exported backups. Explain that an unlocked Windows account with app access remains a risk.

## Privacy defaults

Collect only required patient fields, default communications consent to unknown, minimize dashboard/search exposure, omit clinical content from reminders, exclude patient content from support bundles, and expire temporary exports. Users must be individually attributable; discourage shared accounts.

## Clinical record integrity

Finalized clinical documents are immutable and amended with author/time/reason. Clearly distinguish drafts. Patient identity and allergies display at the point of prescribing. The app must not diagnose, prescribe, interpret results, or invent reference values. Default clinical catalogs/templates require clinic review before production.

## Recovery and access

License expiry never destroys data; backup/export and controlled view remain available. A forgotten owner password uses a documented vendor-assisted/offline recovery design that preserves audit and does not introduce a universal password.

## Review gates

Before release, perform authorization matrix tests, path traversal/file fuzzing, SQL injection checks, dependency audit, update/license signature tamper tests, backup restore drill, privacy review of every export/message/log, and clinical workflow review by a qualified clinic representative.

## Compliance note

Legal/privacy requirements vary by deployment location and clinic. Keep consent, retention, deletion, access, and disclosure policy configurable and obtain local professional review before production; do not claim certification merely because these controls exist.
