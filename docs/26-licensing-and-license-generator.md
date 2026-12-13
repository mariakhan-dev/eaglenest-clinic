# Licensing and License Generator

## Locked EagleNest pattern

Licensing is time-based only. A license grants use until an expiry date; it does not encode feature/module flags. Clinic modules are configured in Settings and are unrelated to licensing.

## Components

1. Clinic app: generates an installation request, imports/verifies license, displays state.
2. EagleNest License Generator: private authenticated web app accessible from mobile/desktop and deployable on Vercel.
3. Signing service: server-only function holding the license private key in protected environment secrets.
4. Audit store: records issued/revoked/replaced licenses and authorized issuer.

The clinic app contains only the public verification key. The private signing key is never embedded in the desktop app, browser JavaScript, source repository, build artifact, log, or database.

## Installation identity

On first run, generate a stable random installation ID and compute a privacy-minimized device fingerprint from approved stable device signals. Store both securely. The displayed request code contains product ID, installation ID/fingerprint hash, app version, and nonce/checksum. It must not expose raw hardware serial values.

Normal OS/app updates must not invalidate the identity. Hardware replacement uses an EagleNest-controlled reissue/reset workflow; never weaken verification through a universal bypass code.

## License payload

Versioned signed payload fields: schema version, license ID, product ID (`eaglenest-clinic`), customer/clinic display name, installation ID/fingerprint hash, issued at, valid from, expires at, issuer ID, optional note, and signature. No feature list or edition flags.

## Generation workflow

1. Clinic app displays/copies request code.
2. EagleNest operator signs into the generator from phone or computer.
3. Enter/scan request, customer name, start and expiry dates, and note.
4. Server validates operator/input and signs the canonical payload.
5. Download/share a `.lic` file or compact activation code.
6. Clinic imports/pastes it; app verifies signature, product, device, dates, and schema locally.
7. Record activation event and show exact expiry.

The generator must require authentication, rate limits, CSRF-safe server actions, issuer audit, secure secrets, and revocation/reissue history. The signing endpoint returns only signed license data.

## States and expiry

- Trial: optional configurable initial period stored with tamper-aware anchors. Current build: 14 days from first run, no grace window.
- Active: valid signed license.
- Grace: short clearly stated transition period, if commercially configured. Current build: 7 days after expiry for signed licenses; new records remain allowed with a visible renewal warning. Trial expiry has no grace.
- Expired: block creation/finalization of new operational records; keep owner access to license renewal, data view, backup, restore verification, and export. Never delete or encrypt customer data as punishment.
- Invalid: signature/product/device/schema mismatch or detected clock manipulation; provide a support/request flow.

Clock rollback detection compares last trusted wall time and monotonic/session evidence conservatively. False positives must be recoverable through a signed reissue.

## Storage and tests

Store the signed payload and state in protected application storage; always reverify cryptographically. Test altered payload/signature, copied license, wrong product/device, boundary timezones, expiry during an open draft, rollback attempts, reissue, restore to another machine, and generator secret absence.
