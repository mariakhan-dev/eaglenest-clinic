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

## Activity guard and install safety

The Rust command layer holds in-memory activity tokens for backup create/verify/stage-restore, encounter draft/finalize/amend, invoice draft/post, and payment receive. Install refuses while any token is active, so a verification or finalization cannot be interrupted by a restart. Browser-side print dialogs are not tracked as tokens; the explicit Install confirmation remains required, and no automatic restart occurs from an automatic check. The guard is in-memory only: an abrupt process exit releases tokens naturally.

## Signing key generation and custody

The updater public key is embedded in the app (`UPDATE_PUBLIC_KEY_B64` in `src-tauri/src/domain/updates.rs` and `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`). It is not a secret. The private key is never stored in this repository, the installer, or the clinic database.

- Generate the key pair on an offline, access-controlled machine with `cargo tauri signer generate -w eaglenest-updater.key`. Protect the key with a strong password.
- Confirm the generated public key matches both locations above before tagging a release. The Rust test `embedded_key_matches_the_configured_plugin_key` guards accidental drift.
- Store the private key and password only as GitHub Actions encrypted secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`; the release workflow refuses to build without them.
- Keep two encrypted organizational recovery copies on separate media (for example, an encrypted hardware token and a sealed encrypted archive) in controlled custody. Record who holds each copy and where; do not email the key or store it in cloud notes.
- A development placeholder key may be committed for local builds. It must never sign a production release, and production installs must be rebuilt with the production public key before first distribution.

## Key recovery and rotation

- **Lost key with no copy:** existing installations cannot trust new artifacts signed by a different key. Recovery requires a manual, out-of-band reinstall or a one-time trust-migration release signed by a copy that is still trusted. Treat this as a security incident.
- **Suspected compromise:** stop publishing, rotate to a new key pair, and ship a trust-migration build that embeds both the old and new public keys until all managed installs have moved. Keep the old key only long enough to sign the migration release.
- **Routine rotation:** publish the new public key in a signed release that still verifies under the old key, then rotate CI secrets after the adoption window.
- **Recovery drill:** at least once per release cycle, restore the key from a recovery copy on an isolated machine, build a throwaway signed artifact, and verify the signature against the embedded public key. Record the drill date and operator.

## Channel metadata and hosting

- `latest.json` is produced by the release workflow (`includeUpdaterJson`) and must be uploaded to the HTTPS host referenced by each channel endpoint (`.../<channel>/latest.json`).
- The static JSON includes platform target, artifact URL, signature, version, publication date, and release notes. Signature verification stays mandatory; a beta or custom channel never disables it.
- Keep the endpoint HTTPS-only. Runtime endpoint and public key are supplied by Rust settings/configuration, never chosen by the React layer.
- The default endpoint in the app is empty/placeholder until EagleNest supplies the production host; an empty endpoint makes checks report `offline` without blocking clinic work.
