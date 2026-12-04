# P0-4 — WhatsApp `wa.me` Opener Allowlist: Result

Status: **PASS (technical, Windows host)** — 2026-12-04
Scope: proof workspace only (`proofs/p0-4-whatsapp-opener`). Clean Windows VM
matrix still pending for final P0-3/4/7/8 VM evidence.

## What was proven

- Pakistani mobile numbers are normalized (local/international/bare forms) to
  `923XXXXXXXXX`; invalid inputs return `INVALID_PHONE`.
- Only `https://wa.me/<digits>?text=<percent-encoded>` URLs are built. Urdu and
  newlines are percent-encoded.
- Every outgoing URL is re-validated before opening: HTTPS only, exact `wa.me`
  host, no port/userinfo/fragment, numeric path, and a single `text` parameter.
- Tauri opener capability is scoped to `https://wa.me/*` / `**` only
  (`capability-default.json`); the plugin call to `https://example.com/` was
  denied.
- Opening a URL never marks a message sent. The manual-open case recorded
  `opened: true, markedSent: false`.

## Commands run

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run-p0-4-proof.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\capture-p0-4-runtime.ps1
```

`run-p0-4-proof.ps1` captures fmt/test/build logs. `capture-p0-4-runtime.ps1`
launches the built native app, captures UI text/screenshot, invokes one approved
open, and stores runtime logs.

## Test results

`cargo test`: **7 passed, 0 failed**.

| Test | Result |
| --- | --- |
| `normalizes_pakistani_mobile_formats` | PASS |
| `rejects_invalid_numbers` | PASS |
| `builds_percent_encoded_wa_me_url` | PASS |
| `rejects_empty_or_oversized_messages` | PASS |
| `accepts_only_approved_whatsapp_urls` | PASS |
| `rejects_dangerous_or_unapproved_urls` | PASS |
| `open_outcome_never_claims_sent` | PASS |

## Native runtime evidence

- `runtime/p0-4-fullpage.png` / `runtime/p0-4-window.png` — native window
  screenshots (CDP full-page capture + window capture).
- `runtime/ui-text.txt` — 7/7 automated PASS cases in the Tauri window,
  including Urdu message preparation, invalid number rejection, dangerous URL
  rejection, lookalike host rejection, and opener capability denial.
- `runtime/ui-text-after-open.txt` — approved open recorded
  `{"outcome":{"opened":true,"markedSent":false},"note":"Browser/WhatsApp opened; send is still manual."}`.
- `runtime/app.stdout.log`, `runtime/app.stderr.log` — no captured stderr.
- `capability-default.json`, `tauri.conf.json` — captured config.

## Checks against the P0-4 acceptance criteria

| Criterion | Evidence |
| --- | --- |
| Approved WhatsApp HTTPS URL opens | Manual open case: `opened:true` |
| `file:`/`javascript:`/arbitrary hosts rejected | Unit tests + UI PASS cases |
| Lookalike host rejected | `https://wa.me.evil.example/...` blocked |
| Offline/open failure recoverable, never marked sent | `OpenOutcome.markedSent=false`; error path does not mark sent |
| Opener capability scoped in config | `capability-default.json` allows only `https://wa.me/*` |
| Unit tests + capability config + native evidence | cargo-test.log, capability, screenshots/ui logs |

## Limitations / follow-ups

- Clean Windows VM matrix still required before closing P0-8/Phase 0 exit gate.
- The approved manual-open case opens the system default handler on the host;
  VM evidence should confirm WhatsApp/browser behavior on a clean machine.
- This proof does not send messages and must never be wired to auto-send.
