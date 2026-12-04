# Settings and Dynamic Configuration

## Principle

Every clinic-dependent value must be configurable from Settings or a dynamic catalog. There is one settings architecture and one permission model; modules must not create hidden local configuration pages that disagree with it.

## Settings navigation

- Clinic Profile: name, logo, contacts, registration text, locations/rooms.
- Doctors & Specialties: profiles, credentials, schedules, signatures.
- Appointments & Queue: types, duration, hours, leave, tokens, priorities, reasons.
- Clinical: templates, sections, vital definitions, favorites, custom fields, document rules.
- Medicines & Investigations: catalogs, forms/routes/frequencies, tests/categories.
- Services & Pricing: services, procedures, price schedules, discounts, tax/rounding.
- Billing & Cash: methods, sequences, receipt rules, cash settings.
- Inventory: module switch, units, locations, negative-stock/batch rules.
- WhatsApp & Reminders: country code, templates, schedules, consent/suppression, broadcast approval.
- Printing & Documents: printers, paper, layouts, numbering, headers/footers.
- Users, Roles & Security: accounts, permissions, inactivity, password policy.
- Branding & Language: customer branding, EagleNest attribution policy, locale, translations.
- Backup & Data: close/schedule settings, destination, retention, restore, lifecycle.
- License & Updates: license state/import, update channel/check schedule/install.
- Help & Diagnostics: onboarding reset, tips, logs, support bundle, opt-in reporting.

## Typed configuration

Each setting has key, scope, type/schema, default, current value, validation, allowed range/options, sensitivity, permission, effective behavior, restart requirement, and audit policy. Invalid combinations are blocked with actionable messages.

## Dynamic catalogs

Catalog pages share search, order, active/archive, aliases, default, import/export, usage count, and duplicate protection. Referenced rows are archived. Seed records are editable and idempotent upgrades never overwrite user edits.

## System invariants

The following are not casual settings: permission enforcement, password hashing, audit append-only behavior, license/update signature verification, final-document immutability, money arithmetic, backup validation, and transaction boundaries. Internal workflow codes remain stable; labels/colors and permitted optional behavior can be configured.

## Change safety

Every setting shows impact. Dangerous changes—restore, sequences, currency, timezone, stock policy, security, license, update channel, or data retention—require owner permission, confirmation, and audit. Effective-dated/snapshotted settings protect historical meaning.

## Import/export

Configuration export excludes secrets, user passwords, licenses, and patient data. Import validates schema/version, previews changes, creates a backup, applies atomically, and never overwrites protected vendor settings.
