# AI Development Operating Contract

This file is mandatory instruction for any AI coding agent working on the project.

## Before coding

1. Read all project documents, then relevant existing code and migrations.
2. Identify the requirement IDs, business invariants, permissions, audit events, settings, errors, and tests affected.
3. State assumptions and conflicts. Do not invent workflow behavior when documents disagree.
4. Work in the existing architecture; do not replace the stack or create a parallel implementation.

## Non-negotiable implementation rules

- Core operation is offline; internet failure cannot block local clinic work.
- React never accesses SQLite/files/license/updater/OS directly or decides authorization/totals/state transitions.
- Tauri commands are thin; Rust application/domain services own rules and atomic transactions.
- Do not hard-code clinic-varying values. Add typed Settings/catalog/migration/UI where a value can legitimately vary.
- Do not turn security/accounting/clinical integrity invariants into toggles.
- Finalized clinical and posted financial records are immutable; amend/reverse with reason and audit.
- Use integer minor units for money and canonical timestamps with configured clinic timezone for display/business dates.
- Every command validates and authorizes independently.
- Every repeatable write is idempotent where duplicate user/system calls are plausible.
- Never expose private license/update signing keys or add a bypass/master key.
- WhatsApp remains prepared/manual; do not automate sending or manufacture delivery status.
- Normal close backup, pre-migration/update backup, verification, and safe restore cannot be stubbed.

## UI rules

Follow `12-ui-ux-design-system.md`. Reuse shared primitives/tokens, align controls, implement every state, preserve drafts, support keyboard/focus/scaling, and avoid generic “vibe-coded” decoration. No page is complete with mock arrays, fake KPIs, dead buttons, or placeholder text.

## Change workflow

For each vertical slice: migration -> repository -> domain/service -> permission/audit -> command/DTO -> typed frontend API -> UI -> unit/integration/component/E2E tests -> help/traceability. Keep commits small and reversible. Do not rewrite unrelated user code.

## Verification report

At handoff list changed files, migrations, implemented workflows, settings/permissions/audit events, tests run/results, manual checks, known limitations, and exact follow-up. Never claim “production ready” without all product acceptance gates.

## Forbidden shortcuts

No localStorage business database, raw SQL in UI/commands, floating money, broad Tauri capabilities, SQLite network share, live DB in synced folder, direct editing of posted/finalized records, disabling TLS/signature verification, storing secrets in repository, silent error swallowing, automatic WhatsApp clicking, or deleting user data to enforce a license.
