# Errors, Diagnostics, and Support

## Error design

Every failure returns stable code, plain-language summary, next action, retryability, and correlation ID. Technical details go to protected logs. Errors must preserve entered drafts whenever possible.

## User recovery patterns

- Validation: focus field, retain draft, explain correction.
- Conflict/stale revision: compare/reload/save copy; never overwrite silently.
- Database busy: bounded retry, then explain which safe action to take.
- Printer/export: keep finalized source intact and allow retry/alternate PDF.
- Disk full: stop before partial commit, identify safe cleanup/settings path.
- WhatsApp/network: copy message/number, retry open, or skip; never mark sent.
- Update: continue current version, retry later, show status.
- Backup: retry/change destination/verify; close warning according to policy.
- Integrity issue: stop risky writes, preserve evidence, guide restore/support.

## Logging

Structured rotating logs include UTC time, severity, component, safe event code, correlation ID, app/schema version, and redacted context. Exclude patient names, phones, identifiers, diagnoses, clinical notes, prescription bodies, passwords, license payloads/private keys, update secrets, and backup passwords.

## Diagnostic bundle

Manual support bundle contains app/OS version, architecture, schema/migration list, enabled-module names, sanitized settings schema/status, database integrity result and counts (not rows), backup/update/license state without secret payload, recent redacted logs, failed job codes, and manifest/checksums. Preview exact categories and require consent before saving/sharing.

Opt-in error reporting is disabled by default. If enabled later, use the same redaction and show endpoint/retention/disable controls in Settings.

## Health screen

Show database integrity/size, attachment size, free disk, last verified backup, backup destination availability, license expiry, current/update version, pending migrations, printer status on test, message opener readiness, and recent failures. Internet is not a general health dependency.

## Support operations

Support tools cannot bypass RBAC, reveal passwords/keys, edit database rows, or silently upload patient data. Repair operations require documented use cases, preview, safety backup, audit, and idempotent tests.
