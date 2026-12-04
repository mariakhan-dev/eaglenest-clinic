# Prescriptions and Medicine Catalog

## Medicine catalog

The clinic controls medicine display name, generic/brand names, strength, form, route, default instructions, favorite tags, active state, and optional stock-item link. Forms, routes, dose frequencies, duration units, timing/food instructions, and languages are dynamic catalogs in Settings.

## Prescription builder

- Search by brand/generic/alias and recent/favorite items.
- Add custom medicine without altering the global catalog unless the user chooses “Save to catalog”.
- Per item: medicine/strength/form, dose, route, frequency, duration, quantity, timing, instructions, sequence.
- Reorder items and duplicate within draft.
- Apply a reusable prescription template only after preview.
- Show structured allergies and current medication context without making an automated decision.

## Workflow

1. Create within an encounter or from the patient profile with prescribing permission.
2. Add medicines, review instructions, add general advice and follow-up.
3. Preview the exact branded output.
4. Finalize with doctor identity and document number snapshot.
5. Print/export; optionally prepare a WhatsApp notification that a prescription is ready. Do not include clinical details by default.

## Templates and favorites

Templates are doctor- or clinic-scoped, named, versioned, searchable, and editable. Applying a template creates editable draft items. Later template/catalog edits do not change past prescriptions or existing drafts without explicit refresh.

## Printing

Settings controls A4/A5/custom supported layout, header, logo, doctor credentials, clinic contacts, footer, signature image, number format, and English/Urdu content. Embed Unicode fonts. Fit routine prescriptions on one page without shrinking below readable size; overflow uses consistent continuation headers.

## Safety and corrections

- Do not provide automatic dosing, interaction, contraindication, or diagnosis claims unless a separately validated clinical module is designed and approved.
- Warnings must identify their source/limit and never silently block or change a prescription.
- Finalized prescriptions are amended/voided with reason; never overwritten.
- A copied prior prescription is clearly marked as a draft derived from a dated source and requires full review.

## Acceptance focus

Keyboard-only prescription entry, mixed English/Urdu rendering, long instructions, custom medicine, archived catalog item, duplicate click, printer failure, and reprint of an old snapshot must all work safely.
