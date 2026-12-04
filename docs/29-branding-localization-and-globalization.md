# Branding, Localization, and Globalization

## Two branding layers

- Product/vendor identity: EagleNest Clinic and “Powered by EagleNest Creations,” product icon, About/support/license/update identity.
- Customer identity: clinic name, short name, logo, address, contacts, registration text, doctor credentials/signatures, document header/footer.

Keep them separate. Customer branding can be configured without modifying binaries. Vendor identity rules cannot be removed through ordinary settings unless a separate commercial white-label agreement is implemented outside time-based licensing.

## Brand surfaces

Login/lock/setup, sidebar/top bar, About, reports, prescriptions, investigation requests, referrals, certificates, invoices, receipts, backup manifest, and diagnostic summary each define which identity appears. Finalized documents snapshot the customer identity used at issuance.

## Localization architecture

- All UI strings use translation keys outside components.
- English ships complete; Urdu architecture and baseline are included.
- Support future right-to-left layout from root direction, not per-component hacks.
- Format dates, times, currency, numbers, names, phone display, and pluralization through locale utilities while storing canonical values.
- User-entered text is UTF-8 and never transliterated automatically.
- PDF/printing embeds Unicode fonts and tests mixed Urdu/English, wrapping, and right-to-left order.

## Configurable regional values

Country/default phone code, clinic timezone, language, date format, 12/24-hour clock, first day of week, currency code/symbol/precision, paper size, address fields, patient identifier labels, and number formats live in Settings.

## Translation workflow

Use stable semantic keys, interpolation with named variables, automated missing/unused-key checks, pseudo-localization, and human review. Never concatenate sentence fragments. Clinical templates and message templates are user content with a language field, versioning, and fallback selection.

## Accessibility

Language changes must not reduce contrast, focus, keyboard order, label association, or document readability. Layout must tolerate 30–50% text expansion. Do not encode meaning through icons or color alone.
