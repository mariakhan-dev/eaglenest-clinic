# P0-8 Clean-VM Runbook (v1.0.0 -> v1.1.0)

Purpose: execute the real install/update path on a clean Windows 10/11 64-bit VM
and capture P0-8 PASS evidence. Do not use production signing keys.

## 0. Inputs prepared on the build machine

`scripts\build-p0-8-update-pair.ps1` builds both versions with one throwaway key
(destroyed after the run), so the v1.1.0 signature verifies against the pubkey
embedded in the v1.0.0 installer:

- `bundle\v1.0.0\EagleNest P0-8 Proof_1.0.0_x64-setup.exe`
- `bundle\v1.1.0\EagleNest P0-8 Proof_1.1.0_x64-setup.exe` + `.exe.sig`
- `bundle\latest.json`
- `proof-public-key.txt`
- `update-pair-sha256.txt`

For NSIS, the updater artifact is the signed `-setup.exe` itself (there is no
separate `.nsis.zip`).

Production keys stay in CI/release secrets only (D-010). Never copy a private
key into the repo, app, logs, or evidence.

## 1. Build the v1.1.0 update artifact

Run `scripts\build-p0-8-update-pair.ps1`. It:

1. generates a throwaway key,
2. builds v1.0.0 and v1.1.0 in the same key session,
3. writes `bundle\latest.json` pointing at the v1.1.0 `.exe`,
4. restores the source version to 1.0.0 and destroys the key.

Keep the v1.0.0 installer and the v1.1.0 `.exe` + `.sig` together; the update
signature must verify against the `pubkey` embedded in the installed app.

## 2. Serve the update over HTTPS with a trusted local certificate

The production endpoint policy requires HTTPS and the exact host
`updates.eaglenest.example`. For the VM proof, use a local HTTPS server and make
the VM trust its certificate; do not ship this override.

1. Install [Caddy](https://caddyserver.com/) on the VM.
2. Copy `latest.json` and the v1.1.0 `.exe` + `.exe.sig` into
   `C:\p0-8-updates\stable\`.
3. `C:\p0-8-updates\Caddyfile`:

   ```caddyfile
   https://updates.eaglenest.example {
       root * C:\p0-8-updates
       file_server
       tls internal
   }
   ```

4. Run `caddy trust` (installs Caddy's local root CA into the Windows trust store).
5. Add to `C:\Windows\System32\drivers\etc\hosts`:

   ```text
   127.0.0.1 updates.eaglenest.example
   ```

6. Start the server and verify in the VM browser:
   `https://updates.eaglenest.example/stable/latest.json` loads without a TLS warning.

Generate `latest.json` from the v1.1.0 artifact:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\make-p0-8-latest-json.ps1 `
  -Version 1.1.0 `
  -Artifact "C:\p0-8-updates\stable\EagleNest P0-8 Proof_1.1.0_x64-setup.nsis.zip" `
  -SignatureFile "C:\p0-8-updates\stable\EagleNest P0-8 Proof_1.1.0_x64-setup.nsis.zip.sig" `
  -BaseUrl https://updates.eaglenest.example/stable `
  -OutFile "C:\p0-8-updates\stable\latest.json"
```

## 3. Clean install (VM-A / VM-B)

1. Revert the VM to a clean snapshot.
2. Verify the installer hash against `bundle\sha256.txt`, then run the NSIS installer.
3. Launch the app and confirm:
   - version `1.0.0`, schema `1`, records `1`, integrity `ok`
   - database under `%APPDATA%\com.eaglenest.proof.p08\clinic.db`
   - install guard: `INSTALL_BLOCKED_NO_BACKUP`
4. Capture a screenshot and the UI text.

## 4. Guard cases (before update)

| Step | Expected |
| --- | --- |
| Toggle active consultation | `INSTALL_BLOCKED_ACTIVE_CONSULTATION` |
| Toggle unsaved changes | `INSTALL_BLOCKED_UNSAVED_CHANGES` |
| Toggle finalizing / backup / restore / print | matching `INSTALL_BLOCKED_*` |
| Clear all toggles, no backup | `INSTALL_BLOCKED_NO_BACKUP` |
| Create verified backup | backup has `verified:true`, `integrity:"ok"`, non-empty SHA-256 |
| Clear all toggles with backup | `INSTALL_ALLOWED` |

## 5. Signed update

1. Click **Check configured update endpoint** -> v1.1.0 available.
2. Tamper cases (one at a time, restore afterwards):
   - flip a byte in the `.nsis.zip` -> check/install must reject the signature
   - change `latest.json` version to `9.9.9` -> signature/version mismatch rejected
   - point the endpoint at a lookalike host -> policy rejection
3. With the correct artifact: **Install update (guarded)**.
4. Confirm installer runs in passive mode, app relaunches as `1.1.0`.
5. Confirm migration/health: schema/records preserved, integrity `ok`.
6. Confirm the pre-update backup folder is retained and still verifies.

## 6. Offline / failure safety

1. Stop Caddy or remove the hosts entry.
2. Click check -> non-blocking error; local read/write work continues.
3. Attempt guarded install -> no install, no data loss.
4. Confirm the app still opens and the pre-update backup is intact.

## 7. Evidence to store

Under `docs/phase-0-evidence/P0-8-windows-installer-update/vm/`:

- `vm-info.txt` (OS build, clean-snapshot note)
- installer/artifact/latest.json hashes
- screenshots per case + UI text
- sanitized app logs with correlation IDs
- `result.md` updated with PASS/FAIL per VM and per case

Do not include private keys, patient data, or unsanitized logs.
