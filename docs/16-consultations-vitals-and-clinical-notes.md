# Consultations, Vitals, and Clinical Notes

## Encounter workspace

The consultation screen prioritizes clinical flow and history. It must support autosaved drafts, explicit finalization, keyboard shortcuts, configurable templates, and rapid reuse of favorites without copying unsafe stale data silently.

## Configurable sections

Templates may define chief complaint, history of present illness, past history, family/social history, review of systems, examination, assessment, diagnosis, plan, advice, procedure, follow-up, and specialty-specific custom sections. Each section defines field type, label, help, required rule, options, units, ordering, and print visibility.

## Vitals

Vital definitions are dynamic: label, code, data type, unit, decimal precision, normal display guidance, min/max input sanity bounds, and enabled/order. Common defaults are temperature, blood pressure, pulse, respiratory rate, SpO2, weight, height, and derived BMI. Guidance values must be clinic-reviewed; they are not diagnostic decisions.

## Workflow

1. Open patient and review alerts/relevant history.
2. Create or resume draft linked to appointment/queue.
3. Assistant may record vitals within permission.
4. Doctor completes configured sections, diagnosis, procedures, prescription, investigations, and follow-up.
5. Review a finalization summary.
6. Finalize, snapshot, and optionally proceed to printing/billing/reminder preparation.

## Draft safety

Autosave after a short idle interval and on section change, using revision checks. Show Saved/Saving/Failed clearly. A failed autosave never discards the local draft. Lock or warn on a stale revision. Never autosign/finalize.

## Diagnosis

Allow free-text diagnosis plus optional codes/favorites. Do not require an online terminology service. Clinics can manage favorites and aliases. Display “provisional” or “confirmed” only when explicitly selected.

## Amendment

After finalization, create an amendment with reason and author. Preserve old versions and printed snapshots. Display current version prominently and allow authorized audit comparison. Do not modify the original final content.

## Clinical safety constraints

- Never infer diagnosis, dosage, pregnancy, allergy, or contraindication.
- Never auto-copy previous prescriptions without an explicit review step.
- Clearly separate patient-reported, assistant-entered, and doctor-authored information.
- Warn when required configured fields are absent; allow emergency override only if configured, permitted, reasoned, and audited.
- Display patient identity on every clinical document preview.
