# P0-6 — Signed License Verification Proof

Status: Design (2026-12-04)

## Goal

Prove offline, time-based license verification with a signature the desktop app
can check using only a public key. No feature/edition flags. Invalid, altered,
wrong-product, wrong-device, wrong-schema, not-yet-valid, expired, grace, and
clock-rollback cases must be distinguishable, and expired/invalid states must
still allow viewing, backup, export, and renewal without deleting data.

## Approach

- **Algorithm:** Ed25519.
- **License file:** JSON document containing
  - `payload`: versioned, fixed-field struct (`schemaVersion`, `licenseId`,
    `productId`, `customerName`, `installationId`, `deviceFingerprint`,
    `issuedAtUnix`, `validFromUnix`, `expiresAtUnix`, `issuerId`, `note`);
  - `signature`: hex Ed25519 signature over the canonical payload bytes.
- **Canonical bytes:** JSON serialization of the payload struct with a fixed
  field order, `deny_unknown_fields` on parse. The verifier re-serializes the
  parsed payload before verifying, so file whitespace/order is irrelevant.
- **App side:** library + verification binary contains only the verification
  key. No signing code or private material in the app artifact.
- **Generator side:** separate package/binary derives a **test-only** signing
  key from a distinctive literal, signs the payload, and emits
  `license.lic` + the public key. This is a proof stub for the real server-only
  generator (D-010).
- **Evaluation:** `Active`, `Grace`, `Expired`, `Invalid(reason)` with
  capabilities: create new records, view data, backup, export, renew/support.
  Expired/invalid keep data access; they only block new operational records.
- **Clock rollback:** compare `now` with a stored last-trusted time; a backwards
  jump beyond skew yields `Invalid(ClockRollback)` until a signed reissue.

## Acceptance Checks

| Check | Expected |
| --- | --- |
| Valid license | Accepted; `Active` |
| Altered payload | Rejected (`SignatureInvalid`) |
| Altered signature | Rejected (`SignatureInvalid`) |
| Wrong public key | Rejected |
| Wrong product | Rejected (`WrongProduct`) |
| Wrong installation/device | Rejected (`WrongInstallation`/`WrongDevice`) |
| Wrong schema | Rejected (`WrongSchema`) |
| Not yet valid | `Invalid(NotYetValid)` with view/backup/export/renew allowed |
| Grace window | `Grace`; new records allowed during grace |
| Expired | `Expired`; new records blocked; view/backup/export/renew allowed |
| Clock rollback | `Invalid(ClockRollback)`; data access retained |
| Private key absent from app binary | Not present in app-sim executable |
| Separate keys | License and update keys are distinct (P0-7) |

## Evidence

- Unit test output.
- Demo: generated `.lic`, public key, evaluation at valid/grace/expired/rolled-
  back times.
- Binary string scan for the test signing key literal.
- Key-custody note (production keys server/CI-only, encrypted recovery,
  custodian pending D-010).

## Out of Scope

- Trial-period anchoring and anti-tamper storage (P13).
- Real generator web app/auth/audit/rate limits (P13).
- Revocation lists (offline v1 uses signed reissue; revocation tracking is a
  server workflow).
- License UI copy and expiry banner (feature slices).
