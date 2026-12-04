# P0-8 Windows Installer / Update — VM Checklist

Date: ____  Operator: ____  Proof version: ____

## Preflight
- [ ] Clean Windows 10/11 64-bit VM snapshot created.
- [ ] No prior EagleNest proof install present (or snapshot reverted).
- [ ] Network available for local proof server only as documented; no production keys.
- [ ] Proof artifacts copied: installer v1.0.0, updater v1.1.0 artifact+sig, `latest.json`, public key, checksums.

## Install (v1.0.0)
- [ ] Installer signature/hash verified before run.
- [ ] NSIS install completes.
- [ ] App launches; shows version 1.0.0.
- [ ] Local SQLite state created in app data directory (not synced/network path).
- [ ] Health check passes.

## Baseline data
- [ ] Create sample record/state in proof app.
- [ ] Confirm record persisted after restart.

## Update guards
- [ ] Set "active consultation" / unsaved / backup-running state; update install blocked with clear reason.
- [ ] Clear blocking state; update still blocked until verified pre-update backup exists.
- [ ] Create verified pre-update backup; backup manifest/checksum recorded.

## Signed update
- [ ] Update check sees v1.1.0 from static `latest.json`.
- [ ] Tampered artifact rejected.
- [ ] Tampered metadata version rejected.
- [ ] Wrong public key / malformed signature rejected.
- [ ] HTTP/lookalike endpoint rejected (where test harness allows).
- [ ] Install v1.1.0 succeeds after guards pass.
- [ ] App relaunches on v1.1.0.

## Post-update
- [ ] Migration/health check passes.
- [ ] Pre-existing sample record/state preserved.
- [ ] New version can write/read state.
- [ ] Pre-update backup retained and verifiable.

## Offline/failure safety
- [ ] With update server unavailable, check reports non-blocking offline state; local work continues.
- [ ] Failed/tampered update does not corrupt existing install/data.

## Evidence captured
- [ ] Screenshots/video notes.
- [ ] Hashes: installer, updater artifact, latest.json, backup package.
- [ ] Sanitized logs with correlation IDs.
- [ ] `result.md` updated (PASS/FAIL + notes).
