# P0-7 — Signed Tauri Updater Verification: Result

Status: **PASS (technical)** — 2026-12-04
Scope: proof workspace only (`proofs/p0-7-signed-updater`). Throwaway key; no
production signing material. The real Tauri updater plugin is exercised in P0-8.

## What was proven

- Static `latest.json` metadata selects a per-target signed artifact for the
  Windows NSIS target.
- Tauri's real base64-wrapped Minisign format verifies the artifact bytes.
- The signed trusted comment binds `version:1.1.0`; metadata that announces a
  different version is rejected even when the artifact signature is valid.
- Missing signed versions are rejected by policy; the explicit legacy flag can
  accept them.
- Tampered artifact bytes, tampered signatures, malformed base64, and a wrong
  public key are all rejected.
- Update endpoints must be HTTPS on the exact allowed host; HTTP, unknown hosts,
  and lookalike hosts are rejected.
- Stable is the default channel; beta is optional and also HTTPS.
- An unreachable update server returns a non-blocking offline outcome; local
  clinical work is never locked.
- Installation is blocked during an active consultation, unsaved changes,
  finalization, backup, restore, or print job, and requires a verified
  pre-update backup.

## Commands run

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-7-proof.ps1
```

The script generates a throwaway Tauri Minisign key, signs the proof artifact
and a unit-test vector, runs tests and the inspection harness, scans for private
key material, then destroys the private key.

Raw evidence: `cargo-test.log`, `inspect.log`, `signer-*.log`, `public-key.txt`,
`signature-decoded.txt`, `key-absence.txt`, `toolchain.txt`, `demo/`.

## Test results

`cargo test`: **6 passed, 0 failed**.

Inspection harness: **18 passed, 0 failed**.

| Case | Result |
| --- | --- |
| Valid static metadata detects update | PASS |
| Same version is not an update | PASS |
| No automatic downgrade | PASS |
| Valid artifact signature + signed version | PASS |
| Tampered artifact rejected | PASS |
| Tampered announced version rejected (`signedVersionMismatch`) | PASS |
| Wrong public key rejected | PASS |
| Malformed signature rejected | PASS |
| Missing signed version rejected by policy | PASS |
| Signed version optional for explicit legacy release | PASS |
| HTTP endpoint rejected | PASS |
| Untrusted host rejected | PASS |
| Lookalike host rejected | PASS |
| Offline check is non-blocking | PASS |
| Install allowed when idle and backed up | PASS |
| Install blocked during six unsafe workflow states | PASS |
| Install blocked without pre-update backup | PASS |
| Stable default, beta optional, HTTPS + signed | PASS |

Artifact SHA-256: `ae1854864f3da567216d52064a63ae7b2a17c522f1683ccede11663fc1fe16cd`.

## Demo evidence (`demo/`)

- `latest.json` — static release metadata for `windows-x86_64-nsis`.
- `EagleNest_1.1.0_x64-setup.exe` — fictional proof payload (not an installer).
- `artifact.sig` — version-bound Tauri Minisign signature.
- `artifact-no-version.sig` — legacy signature without a version binding.
- `public-key.txt` — throwaway verification key only.
- `result.json` — machine-readable case results.

## Checks against the P0-7 acceptance criteria

| Criterion | Evidence |
| --- | --- |
| Signed artifacts verified before install | `inspect.log` + 6 unit tests |
| Tampering/wrong key rejected | `tampered_*`, `wrong_public_key_rejected` |
| Metadata cannot swap versions | `tampered_metadata_version_rejected` |
| HTTPS + exact-host policy | `http_*`, `untrusted_host`, `lookalike_host` |
| Stable default / beta optional | `stable_default_beta_optional_https_and_signed` |
| Offline failure never blocks work | `offline_check_is_non_blocking` |
| Install will not interrupt clinical work | `install_blocked_during_unsafe_workflow` |
| Pre-update backup required | `install_blocked_without_pre_update_backup` |
| Private key absent from app artifact | `key-absence.txt` (ABSENT, positive control PRESENT) |

## Key-custody note (D-010)

- The proof generates a **throwaway** key per run under `%TEMP%`, uses it, and
  deletes the directory (`private_key_destroyed=True`). Only the public key is
  retained in evidence.
- Production update keys will live only in CI/release secrets or the signing
  service, never in the repository, app, logs, or build artifacts.
- Encrypted organizational recovery copies and a **named custodian** remain
  pending (D-010).

## Limitations / follow-ups

- This proof mirrors the official updater verification primitives; P0-8 must
  exercise the real `tauri-plugin-updater` install path end to end.
- A clean Windows VM run (Windows 10 and 11) is still required for P0-7/P0-8.
- `latest.json` is static in this proof. The production release workflow that
  publishes it is part of P14.
- Update checks must remain user-triggerable and must not auto-install during
  clinical work; the guard above is the policy input to that UI.
