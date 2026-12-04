# EagleNest Clinic Management System

Implementation-ready documentation for a production-grade, offline-first Windows application for individual doctors and small-to-medium clinics.

## Locked product baseline

- Desktop application built with Tauri 2, a TypeScript/React frontend, Rust application services, and SQLite.
- Normal clinic work must never depend on internet availability.
- Version 1 is optimized for one Windows computer. The domain and application layers must remain ready for a later LAN/multi-device edition; never place a SQLite file on a shared network folder.
- Simple patient journey: register or find patient, place in queue, record consultation, produce prescription/investigation request, collect payment, schedule follow-up, and prepare a WhatsApp message.
- Clinical, financial, and stock mutations are authorized and committed through Rust-owned atomic transactions.
- All clinic-specific values live in Settings or dynamic catalogs. UI components must not hard-code doctors, specialties, consultation types, fees, medicines, tests, services, appointment durations, templates, printers, numbering, branding, or locale rules.
- A small set of internal workflow codes remains system-controlled when changing it would break business invariants. Settings may control labels, colors, availability, defaults, and transitions only where explicitly allowed.
- WhatsApp is assisted/manual: the app renders a ready-made message, opens the selected patient chat, and the user presses Send. Version 1 must not scrape WhatsApp, automate clicks, or claim delivery confirmation.
- Signed online application updates are supported, but offline use continues when update checks fail.
- Automatic verified backup on normal application close is mandatory, with scheduled, manual, pre-update, and pre-migration backups.
- Time-based licensing follows the EagleNest POS pattern: signed, device-bound license; private-key license generator hosted separately; no module or feature locking.
- Brand globalization, localization, onboarding, diagnostics, audit, backup, printing, and settings are reusable platform capabilities.

## Documentation map

| File | Purpose |
| --- | --- |
| `01-product-vision-and-scope.md` | Product boundaries, users, assumptions, editions |
| `02-software-requirements-specification.md` | Functional and non-functional requirements |
| `03-domain-language-and-statuses.md` | Canonical terms, lifecycle states, invariants |
| `04-system-architecture.md` | Layered offline architecture and data flow |
| `05-technology-stack.md` | Locked tools, dependencies, and constraints |
| `06-project-structure.md` | Repository and feature organization |
| `07-database-design.md` | Entity model, relations, constraints, migrations |
| `08-data-dictionary.md` | Important tables and fields |
| `09-business-rules-and-atomic-transactions.md` | Authoritative rules and transaction boundaries |
| `10-tauri-rust-backend.md` | Commands, services, repositories, errors |
| `11-frontend-architecture.md` | React application patterns and state |
| `12-ui-ux-design-system.md` | Pixel-disciplined visual and interaction rules |
| `13-dashboard-and-navigation.md` | Dashboard, app shell, and Quick Add |
| `14-patients-and-medical-records.md` | Patient registration, history, privacy |
| `15-appointments-queue-and-followups.md` | Calendar, tokens, queue, follow-ups |
| `16-consultations-vitals-and-clinical-notes.md` | Encounter workflow and clinical templates |
| `17-prescriptions-and-medicine-catalog.md` | Prescription builder and printing |
| `18-investigations-documents-and-referrals.md` | Lab/imaging orders, results, certificates |
| `19-services-procedures-and-billing.md` | Configurable services, invoices, payments, dues |
| `20-expenses-cash-and-financial-reports.md` | Expense and cash workflows |
| `21-inventory-and-consumables.md` | Optional medicine/consumable stock |
| `22-whatsapp-reminders-and-broadcasts.md` | Manual-send messaging center |
| `23-reports-printing-and-export.md` | Operational, clinical, and financial outputs |
| `24-authentication-rbac-and-audit.md` | Sessions, permissions, audit trail |
| `25-settings-and-dynamic-configuration.md` | Central configuration contract |
| `26-licensing-and-license-generator.md` | EagleNest time-based licensing |
| `27-backup-restore-and-data-lifecycle.md` | Backup-on-close and safe recovery |
| `28-online-updates-packaging-and-release.md` | Signed updater and release workflow |
| `29-branding-localization-and-globalization.md` | Vendor/customer branding and locales |
| `30-onboarding-demo-and-contextual-help.md` | First-run setup and guided workflows |
| `31-security-privacy-and-clinical-safety.md` | Data protection and safety boundaries |
| `32-errors-diagnostics-and-support.md` | Recovery, logs, support bundles |
| `33-testing-and-quality-assurance.md` | Automated and manual test strategy |
| `34-performance-reliability-and-accessibility.md` | Budgets and resilience |
| `35-implementation-plan.md` | Ordered delivery plan and phase gates |
| `36-acceptance-criteria.md` | Product-wide definition of done |
| `37-default-seed-data.md` | Editable starter catalogs and templates |
| `38-ai-development-operating-contract.md` | Mandatory rules for an AI coding agent |
| `39-future-lan-and-multi-device-edition.md` | Safe route to clinic-wide concurrent use |
| `40-requirements-traceability-matrix.md` | Requirement-to-document verification |

## Authority order

If documents appear to conflict, use this order: explicit confirmed requirement, business rules and transaction rules, database constraints, security/privacy rules, module specification, UI specification, implementation plan. Resolve ambiguity by updating the documents before writing code.

## Completion rule

The coding agent must implement a complete vertical slice, including permissions, validation, transaction, audit, error state, tests, and documentation. A screen that stores mock data or bypasses the Rust service layer is not complete.
