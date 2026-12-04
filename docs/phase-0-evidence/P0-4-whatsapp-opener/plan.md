# P0-4 — WhatsApp `wa.me` Opener Allowlist: Plan

Status: in progress (technical proof)
Proof workspace: `proofs/p0-4-whatsapp-opener`

## Goal

Prove that EagleNest can prepare a normalized WhatsApp link for Pakistani
numbers, open it through the Tauri opener plugin, and refuse every unapproved
scheme/host — while never claiming a message was sent.

## Acceptance criteria (from `41-build-readiness-and-phase-0-plan.md`)

- Approved WhatsApp HTTPS URL opens through the native shell.
- `file:`, `javascript:`, arbitrary HTTPS hosts, lookalike hosts, credentials,
  ports, and fragments are rejected.
- Opening failure is recoverable and never marked sent.
- The opener capability is scoped in configuration, not only in UI code.
- Unit tests + capability config + native/manual evidence exist.

## Design

1. **Rust owns normalization.** Accept `03XX-XXXXXXX`, `+92...`, `0092...`,
   `92...`, and bare `3XXXXXXXXX`; reject letters, wrong country codes, wrong
   lengths, and non-mobile numbers. Normalize to `923XXXXXXXXX`.
2. **Rust builds the URL.** Only
   `https://wa.me/<normalized>?text=<percent-encoded message>` is produced.
   Spaces, newlines, and Urdu are percent-encoded.
3. **Re-validate before opening.** Parse the outgoing URL again and require:
   `https`, exact `wa.me`, no port/userinfo/fragment, numeric path 8–15 digits,
   and at most one `text` parameter.
4. **Defense in depth.** `src-tauri/capabilities/default.json` grants only
   `opener:allow-open-url` for `https://wa.me/*`; `allow-default-urls` is not
   enabled, so even a compromised UI cannot open arbitrary URLs.
5. **Manual send only.** `OpenOutcome { opened, markedSent: false }`; opening
   the browser/WhatsApp is not sending. The UI never records sent status.
6. **Native cases.** A self-running proof page runs inside the Tauri window and
   reports pass/fail for valid prepare, invalid phone, dangerous URLs, lookalike
   host, and capability denial. The capture script screenshots the completed
   cases and then invokes the approved open once.

## Evidence to capture

- `cargo test` log (unit tests).
- Capability file in evidence.
- Native window screenshot + UI text with 7/7 PASS.
- `app.stdout.log` / `app.stderr.log`.
- Manual/VM checklist (pending clean VM).

## Negative cases

| Input | Expected |
| --- | --- |
| `javascript:alert(1)` | `URL_NOT_ALLOWED` |
| `file:///C:/Windows/System32/calc.exe` | `URL_NOT_ALLOWED` |
| `https://evil.example/...` | `URL_NOT_ALLOWED` |
| `https://wa.me.evil.example/...` | `URL_NOT_ALLOWED` |
| `https://wa.me@evil.example/...` | `URL_NOT_ALLOWED` |
| `https://user:pass@wa.me/...` | `URL_NOT_ALLOWED` |
| `https://wa.me:444/...` | `URL_NOT_ALLOWED` |
| `https://wa.me/not-a-number?text=hi` | `URL_NOT_ALLOWED` |
| `http://wa.me/...` | `URL_NOT_ALLOWED` |
| opener plugin called with `https://example.com/` | capability denied |
| phone `12345` | `INVALID_PHONE` |
