# Frontend Architecture

## Application model

The frontend is a bundled React/TypeScript application inside Tauri. It renders state and collects intent; it does not own clinical, financial, security, license, update, or backup decisions.

## Data and state

- TanStack Query: Tauri command reads/mutations and narrow invalidation.
- React Hook Form + Zod: form drafts and immediate format validation.
- Component state: transient interaction only.
- Typed preference store: theme density, collapsed navigation, and similar UI-only choices.
- Never mirror authoritative patient/finance data into a general global store.

## Invoke gateway

Components call feature APIs, never raw `invoke`. One central gateway adds DTO version, correlation/idempotency keys, timeout policy for safe commands, and typed error mapping. Mutations disable duplicate submit and show deterministic pending/success/error states.

## Route groups

`/dashboard`, `/patients`, `/patients/:id`, `/appointments`, `/queue`, `/consultations/:id`, `/prescriptions`, `/investigations`, `/billing`, `/dues`, `/expenses`, `/inventory`, `/messages`, `/reports`, `/users`, `/audit`, `/settings`, `/backup`, `/license`, `/updates`, `/help`.

## Shared patterns

- Page header: title, short description, primary action, relevant secondary actions.
- Data table: toolbar, search, saved filters, density, columns, pagination, and complete states.
- Entity picker: fast keyboard search, recent items, create-with-permission.
- Patient banner: patient number, age/sex, phone, important allergy alert, and privacy-safe collapse.
- Timeline: typed events with permissions and clear source.
- Form section: heading, explanation, validation summary, and stable layout.
- Print preview: exact document preview, printer/paper/copies, PDF export.
- Confirm dialog: consequence, target, reason when required, and safe focus.

## Forms

Preserve drafts after validation failure. Warn before discarding dirty forms. Focus the first invalid field. Use inline field errors and a top summary for long clinical forms. Autosave only drafts, never finalize/post automatically.

## Permission UX

Hide unavailable modules/actions for simplicity. Direct access shows a clear permission screen. Never show a button that predictably fails due to role. Backend remains authoritative.

## Online action UX

WhatsApp and update actions show localized online status only in their relevant panels. Timeouts must return control. The rest of the app never displays a blocking “offline” state.
