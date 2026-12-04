# Online Updates, Packaging, and Release

## Goal

Deliver safe remote Windows updates without asking clients to manually reinstall, while keeping the clinic fully usable offline. Use the official Tauri 2 updater; updater artifacts must be signed, and signature verification must never be disabled.

## Release architecture

- Git tag and CI build produce Windows installer/updater artifact and `.sig`.
- EagleNest hosts HTTPS update metadata and artifacts using either a static `latest.json` plus object/release storage or a small dynamic release endpoint.
- The desktop embeds the Tauri updater public key and endpoint.
- The signing private key/password live only in secured CI/EagleNest release secrets. Losing the private key prevents trusted updates to existing installations; maintain encrypted organizational recovery copies with access control.

The endpoint returns valid SemVer, release notes, publication date, platform artifact URL, and signature. Production must use HTTPS. Keep stable/beta channel choice in Settings, default stable; custom channels must not weaken signing.

## Client workflow

1. Check at startup after the UI becomes usable, at a configured interval, or via Check Now.
2. If offline/timeout/no update, record a non-blocking status and continue.
3. Show version, size, release notes, importance, and Download action.
4. Download in background with progress/pause/cancel where supported.
5. Let the updater verify the mandatory artifact signature.
6. Before install, ensure no unsaved/finalizing encounter, invoice, backup, restore, or print job; create a verified pre-update backup.
7. Ask to Install and Restart Now or Later. Never restart during an active consultation without explicit confirmation.
8. On first launch, run supported migrations and health checks; retain pre-update backup until stabilization.

## Mandatory updates

Avoid hard-blocking normal clinical work. A critical-security update may show a persistent warning and owner approval requirement, but an unavailable server/internet must not lock the local system. License expiry and app update policy remain separate.

## Compatibility and rollback

Every release declares minimum/maximum supported schema and upgrade path. Database migrations are forward-only and backed up. If startup migration fails, stop new writes and restore the pre-update data/application through documented recovery; do not attempt an unsafe automatic binary downgrade against a newer schema.

## Release checklist

- Version/tag/changelog aligned.
- Frontend/Rust/unit/integration/E2E tests pass.
- Dependency/security audits pass.
- Clean Windows install and update from oldest supported version tested.
- Artifact hash/signature and metadata validated.
- Backup, migration, relaunch, license, offline, proxy/timeout, low-disk, interrupted download tested.
- Release notes state user-visible change, migration/backup behavior, and known issue.

## Update settings/UI

Settings shows current version, channel, automatic check toggle/interval, download behavior, last check/result, pending update, release notes, and Check Now. Installation permission is separate from check/download. Audit check metadata minimally and install outcome/version; do not log network secrets.

Reference: official Tauri updater behavior and current configuration must be checked against https://v2.tauri.app/plugin/updater/ during implementation.
