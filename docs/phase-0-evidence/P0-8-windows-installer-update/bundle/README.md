# P0-8 bundle evidence index

Published copies of the real signed NSIS artifacts built on 2026-12-04 with a
throwaway key (destroyed after the build). Do not use these for production.

```text
bundle/
  v1.0.0/
    EagleNest P0-8 Proof_1.0.0_x64-setup.exe
    EagleNest P0-8 Proof_1.0.0_x64-setup.exe.sig
  v1.1.0/
    EagleNest P0-8 Proof_1.1.0_x64-setup.exe
    EagleNest P0-8 Proof_1.1.0_x64-setup.exe.sig
  latest.json
```

- For NSIS, the signed `-setup.exe` is the updater artifact.
- `latest.json` points at the v1.1.0 `.exe` with spaces percent-encoded.
- `update-pair-sha256.txt` records artifact hashes.
- Verify with `docs/phase-0-evidence/P0-8-windows-installer-update/p0-7-verifies-1.1.0.log`.

The v1.1.0 signature must verify against the public key embedded in the v1.0.0
installer; both were produced in the same key session.
