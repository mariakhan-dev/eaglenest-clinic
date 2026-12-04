# Backup, Restore, and Data Lifecycle

## Required backup triggers

- Automatic on every successful normal application close when enabled; enabled by default after destination setup.
- Scheduled once per configured day/idle window.
- Manual Back Up Now.
- Automatic before database migration, application update installation, restore, bulk import, merge, or dangerous configuration migration.

If nothing changed since the last verified backup, close may record “not needed” instead of duplicating bytes. The user can configure destination/retention but cannot disable pre-migration/update safety backups.

## Backup contents

Consistent SQLite snapshot, patient attachments, managed logos/signatures, custom templates, configuration, schema/app version manifest, file inventory, SHA-256 checksums, and minimal recovery metadata. Exclude caches, downloaded installers, temporary exports, and routine logs unless explicitly requested.

## Backup-on-close workflow

1. Intercept normal close and prevent immediate termination.
2. Flush/confirm safe draft persistence and stop new writes.
3. If backup is due, show compact “Securing clinic data…” progress with Cancel Close, not Cancel Backup after finalization begins.
4. Use SQLite backup API/checkpoint-aware snapshot; never copy a live WAL database blindly.
5. Stage referenced files, manifest, and checksums.
6. Verify database integrity and package completeness.
7. Atomically rename final package and record history/audit.
8. Close. On failure, show Retry, Choose Location, or Exit Without Backup with explicit warning and permission policy.

Forced process termination/power loss cannot guarantee close backup; scheduled and last-known backups cover this case.

## Rotation

Configurable policy with recommended baseline 7 daily, 4 weekly, 6 monthly, plus protected pre-update/pre-migration snapshots until successful stabilization. Delete only packages managed by the app, only after a newly verified backup exists.

## Destinations

Allow a local folder, external drive, or folder synchronized by OneDrive/Google Drive. Write the completed closed package to the chosen folder; never place/synchronize the live database there. Detect unavailable/removable destinations and fall back to a configured safe local location while warning the owner.

## Restore

Validate package format/version, checksums, database integrity, clinic metadata, required space, and compatibility. Show date, clinic, app/schema version, counts, attachment size, and overwrite warning. Create a current-data safety backup, stage restore, migrate if supported, run integrity/count checks, atomically switch, restart, and record audit. Failure leaves current data usable.

## Encryption and recovery

Offer password-encrypted exported backups; forgotten passwords are unrecoverable. Do not store plaintext passwords. Include Verify Backup and a documented quarterly clean-profile restore drill.

## Data lifecycle

Archive referenced master data. Preserve finalized clinical/financial history and use amendments/reversals. Delete temporary exports/cache by safe retention. Provide previewable orphan-file cleanup. Approved permanent deletion/anonymization must be permissioned, reasoned, scoped, and audited.
