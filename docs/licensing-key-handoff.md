# Licensing key handoff (safe process)

This app uses **14-day trial + manual signed-license import** (unchanged). For real commercial licensing, EagleNest needs an Ed25519 keypair.

## Security rules (must follow)

- **Maria (owner) generates the keypair herself.**
- **Private key stays only with Maria** (offline/encrypted backup). Never put it in the app, this repo, chat, email, cloud notes, or GitHub.
- **Only the public key is shared** with the developer to embed in the app.
- The public key is not a secret. The private key is the secret.

## 1) Maria generates the keypair (Windows, on her own PC)

Prerequisite: Node.js installed (`node -v`).
power
Run this in PowerShell in a safe local folder (not a synced/cloud folder):

```powershell
node -e "const {generateKeyPairSync}=require('crypto'); const fs=require('fs'); const {publicKey,privateKey}=generateKeyPairSync('ed25519'); const pub=Buffer.from(publicKey.export({format:'jwk'}).x,'base64url').toString('base64'); fs.writeFileSync('eaglenest-license-private.pem', privateKey.export({format:'pem',type:'pkcs8'}), {encoding:'utf8'}); fs.writeFileSync('eaglenest-license-public.txt', pub, {encoding:'utf8'}); console.log('PUBLIC KEY (safe to share):'); console.log(pub); console.log(''); console.log('Saved: eaglenest-license-public.txt (share this)'); console.log('Saved: eaglenest-license-private.pem (KEEP SECRET - DO NOT SHARE)');"
```

What this creates:
- `eaglenest-license-public.txt` — **safe to share** (32-byte Ed25519 public key, base64).
- `eaglenest-license-private.pem` — **SECRET**. Keep only with Maria.

After running:
- Copy `eaglenest-license-private.pem` to **two secure offline backups** (for example encrypted USB + sealed encrypted copy). Record custodian.
- Do **not** upload the private key anywhere.

## 2) What Maria sends to developer

Send only this value (the public key), for example:

```text
PUBLIC_KEY_B64=<value from eaglenest-license-public.txt>
```

Do not send the `.pem` file.

## 3) What developer does after receiving public key

1. Replace `PUBLIC_KEY_B64` in `src-tauri/src/application/license.rs` with Maria’s public key.
2. Rebuild the installer (`npm run tauri build`).
3. Test on a clean machine:
   - app shows trial / license status
   - request code is generated
   - Maria signs a license using her private key (offline/private process)
   - import signed `.lic`/JSON license succeeds
   - wrong-device / tampered / expired license is rejected

## 4) Signed license format expected by the app

The app imports a JSON object with this shape (signature is base64 Ed25519 signature over canonical JSON bytes of `payload`):

```json
{
  "payload": {
    "schemaVersion": 1,
    "licenseId": "lic-001",
    "productId": "eaglenest-clinic",
    "customerName": "Clinic Name",
    "installationId": "<from app request/status>",
    "deviceHash": "<from app request/status>",
    "issuedAt": "2026-12-25T00:00:00Z",
    "validFrom": "2026-12-25T00:00:00Z",
    "expiresAt": "2027-12-25T00:00:00Z",
    "issuerId": "maria-owner",
    "note": "Annual license"
  },
  "signature": "<base64 Ed25519 signature>",
  "algorithm": "ed25519"
}
```

Important:
- `productId` must be `eaglenest-clinic`.
- `installationId` and `deviceHash` must match the target machine's app request/status.
- Dates must be RFC 3339 (example: `2026-12-25T00:00:00Z`).
- Signature is over the canonical JSON payload bytes (same field order as above).

## 5) Optional local signing helper (run only on Maria's machine)

If Maria needs a manual way to sign licenses (no private web generator yet), save this as `sign-license.mjs` on her own PC and run it locally. It reads the private key from a local file; it does not send anything anywhere.

```js
import fs from 'node:fs';
import crypto from 'node:crypto';

const [,, privateKeyPath, payloadPath, outPath] = process.argv;
if (!privateKeyPath || !payloadPath || !outPath) {
  console.error('Usage: node sign-license.mjs <private-key.pem> <payload.json> <signed-license.lic>');
  process.exit(2);
}

const privateKey = crypto.createPrivateKey(fs.readFileSync(privateKeyPath, 'utf8'));
const payload = JSON.parse(fs.readFileSync(payloadPath, 'utf8'));

// Keep canonical field order expected by the app.
const canonical = {
  schemaVersion: payload.schemaVersion,
  licenseId: payload.licenseId,
  productId: payload.productId,
  customerName: payload.customerName,
  installationId: payload.installationId,
  deviceHash: payload.deviceHash,
  issuedAt: payload.issuedAt,
  validFrom: payload.validFrom,
  expiresAt: payload.expiresAt,
  issuerId: payload.issuerId,
  note: payload.note ?? null,
};

const data = Buffer.from(JSON.stringify(canonical));
const signature = crypto.sign(null, data, privateKey).toString('base64');
const signed = { payload: canonical, signature, algorithm: 'ed25519' };
fs.writeFileSync(outPath, JSON.stringify(signed, null, 2));
console.log('Signed license written to:', outPath);
console.log('No private key was printed.');
```

Example:

```powershell
node sign-license.mjs .\eaglenest-license-private.pem .\payload.json .\customer.lic
```

`payload.json` contains only the payload fields (no signature). The output `.lic` file is what the clinic app imports.

## 6) Current status / notes

- Current app build contains a **development placeholder** public key (`src-tauri/src/application/license.rs`). It must be replaced before real commercial use.
- Trial is 14 days. Grace for signed expired license is 7 days (existing behavior). Expired/invalid licenses block new operational writes but still allow license renewal, viewing, backup, restore, and export.
- No online update hosting / no D-010 production updater key work is included in this flow.
