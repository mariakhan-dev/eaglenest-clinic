# P0-6 — Signed License Verification: Result

Status: **PASS (technical)** — 2026-12-04
Scope: proof workspace only (`proofs/p0-6-signed-license`,
`proofs/p0-6-license-generator`); no production signing material.

## What was proven

A time-only license can be signed offline (Ed25519) by a separate generator and
verified by the app using only a public key. Verification distinguishes active,
grace, expired, not-yet-valid, clock-rollback, tampered payload/signature, wrong
product, wrong installation/device, wrong schema, and wrong public key. Expired
or invalid states keep view/backup/export/renew capabilities and block only new
operational records. The app-side binary does not contain the test signing key.

## Commands run

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-6-proof.ps1
```

Raw evidence: `cargo-test.log`, `generator.log`, `verify.log`,
`key-absence.txt`, `toolchain.txt`.

## Test results

`cargo test`: **11 passed, 0 failed**.

| Test | Result |
| --- | --- |
| Valid license → Active | PASS |
| Altered payload → SignatureInvalid | PASS |
| Altered signature → SignatureInvalid | PASS |
| Wrong public key → rejected | PASS |
| Wrong product → rejected | PASS |
| Wrong installation and device → rejected | PASS |
| Wrong schema → rejected | PASS |
| Not yet valid → invalid, read-only + renewal | PASS |
| Grace allows new records | PASS |
| Expired blocks new records, keeps view/backup/export/renew | PASS |
| Clock rollback → invalid, data still accessible | PASS |
| Small clock skew tolerated | PASS |

## Demo evidence (`demo/`)

- `demo/license.lic` — signed payload:
  - license `LIC-PROOF-2026-0001`, product `eaglenest-clinic`,
    installation `install-proof-001`, issuer `issuer-proof`;
  - valid from `1764547200`, expires `1796083200`;
  - fictional customer and device fingerprint.
- `demo/public-key.txt` — verification key only.
- `verify.log` cases:
  - active → `LICENSE_ACTIVE`, all capabilities true;
  - grace → `LICENSE_GRACE`, new records true;
  - expired → `LICENSE_EXPIRED`, new records false, view/backup/export/
    renew true;
  - not yet valid → `LICENSE_NOT_YET_VALID`, read-only with renewal;
  - clock rollback → `LICENSE_CLOCK_ROLLBACK`, read-only with renewal;
  - tampered payload/signature → `LICENSE_SIGNATURE_INVALID`.
- `key-absence.txt`:
  - app binary (`p0_6_verify.exe`) marker **ABSENT**;
  - generator binary marker **PRESENT** (positive control).

## Checks against the P0-6 acceptance criteria

| Criterion | Evidence |
| --- | --- |
| Valid license accepted | `valid_active` |
| Altered payload/signature rejected | Tests + `tampered_*` |
| Wrong product/device/schema rejected | Unit tests |
| Expired/invalid cases distinguished | `LICENSE_EXPIRED`, `LICENSE_NOT_YET_VALID`, `LICENSE_CLOCK_ROLLBACK` |
| Expiry keeps data access | `Capabilities::read_only_with_renewal` |
| Private key absent from app artifact | `key-absence.txt` |
| Separate license/update keys | License key is Ed25519 test key; P0-7 uses its own throwaway Tauri Minisign key |
| Generator separable from app | Two crates; app crate has verification only |

## Key-custody note (D-010)

- The proof generator derives a **test-only** key from the public literal
  `eaglenest P0-6 proof-only signing key`. It is not a secret and must never be
  used for commercial licenses.
- Production license private keys will live only in the server/CI signing
  service, never in the desktop app, repository, logs, build artifacts, or
  database.
- Encrypted organizational recovery copies and a **named custodian** remain
  pending (D-010).
- Revocation is handled by signed reissue in offline V1; a revocation service
  is a later server workflow.

## Limitations / follow-ups

- Trial anchoring and tamper-resistant last-seen storage are P13.
- The real Generator web app (auth, audit, rate limits, deployment) is P13.
- License UI/banner copy is implemented with the license feature slice.
- No clean-VM run yet; expiry/clock behavior will be re-exercised in P13/P0-8.
