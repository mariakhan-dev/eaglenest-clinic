# WhatsApp, Reminders, and Broadcasts

## Locked method

Version 1 uses assisted manual sending only. The app prepares a message and opens WhatsApp/WhatsApp Web for the selected phone number. The clinic user reviews it and presses Send. The app does not use an unofficial WhatsApp automation library, scrape chats, control the browser, store WhatsApp credentials, or claim delivery/read confirmation.

## Technical opening flow

1. Normalize country code using Settings; show unresolved/invalid numbers.
2. Render the selected template from a strict placeholder allowlist.
3. Show recipient and exact message preview.
4. Require user confirmation.
5. Build an HTTPS `wa.me/<number>?text=<percent-encoded-message>` URL.
6. Ask the Tauri opener adapter to open it; opener permissions allow only approved WhatsApp HTTPS hosts.
7. Record `opened`, then let the user mark Sent manually, Skipped, or Failed.

Opening a URL is not sending. UI and reports must say “Manually marked sent,” not “Delivered.”

## Template engine

Templates have name, purpose, language, body, allowed variables, version, default flag, and active state. Supported sources include patient first/full name, clinic name/phone, doctor name, appointment date/time, token, follow-up date, generic balance amount, and safe custom text. Unknown/missing variables fail preview; never leak raw placeholder syntax.

Default templates cover appointment confirmation, upcoming appointment reminder, reschedule, cancellation, follow-up due, document/report ready, payment receipt, balance reminder, clinic closure, and general announcement. All can be edited/archived in Settings.

## Reminder queue

Local scheduler creates due items from appointments, follow-ups, balances, and configured rules. Items appear even without internet. Filters: due/overdue, purpose, doctor, date, consent, valid number, and status. Snooze changes the due time; skip requires an optional/configured reason.

## Broadcast workflow

1. Choose purpose and template.
2. Select recipients using explicit filters/tags or a reviewed list.
3. Apply consent, opt-out, archive, missing/invalid number, and duplicate-number exclusions.
4. Show counts and a sample rendered preview.
5. Freeze the recipient/message snapshot on confirmation.
6. Process one recipient at a time: Open WhatsApp, user sends, user marks outcome, Next.
7. Pause/resume safely and report manual outcomes.

Do not offer “Send All Automatically.” Add configurable pacing hints to reduce mistakes; pacing does not automate WhatsApp.

## Privacy and safety

- Default reminders disclose no diagnosis, medicine, test result, or sensitive condition.
- Show a sensitivity warning when a custom template includes clinical placeholders.
- Store consent/preference and suppression reason/time.
- Broadcast preview warns about shared phone numbers and guardians.
- Permission groups: template manage, reminder view/send, broadcast create/approve/process, communication report.

## Failure handling

Invalid number, opener unavailable, WhatsApp unavailable, no internet, and user cancellation remain recoverable. Failed opening never marks sent. The user can copy the rendered message/number as a fallback, with audit only of the action metadata.
