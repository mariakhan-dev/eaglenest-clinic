# Services, Procedures, and Billing

## Dynamic service catalog

Clinics configure consultation types, follow-up fees, procedures, injections, dressing, certificates, tests, packages, and other services. Each service has name/code/category, unit, default duration, default price, tax profile, doctor applicability, stock-consumption template, active dates, and active state.

Price schedules may vary by doctor, effective date, or patient category. Historical invoices keep snapshots. The system must not hard-code any price or service.

## Billing workflow

1. Start from patient/encounter/queue or create a permitted standalone draft.
2. Add suggested encounter services only after user confirmation.
3. Add/remove lines, quantity, permitted discount, and notes.
4. Review totals calculated by Rust.
5. Post invoice.
6. Optionally receive full/partial payment in the same transaction.
7. Print receipt and prepare a non-sensitive WhatsApp payment/dues message.

## Invariants

- Draft invoices are editable; posted invoices are immutable.
- Discounts above role limit require an authorized override and reason.
- Totals use integer minor units and configured rounding.
- Sequence numbers are allocated only during posting.
- Cancel/void creates reversal entries; no deletion.
- An encounter may link multiple invoices, but duplicated automatic service lines are prevented by source keys.

## Patient dues and advances

The patient account shows invoices, receipts, allocations, reversals, refunds, credit/advance, and running balance. Receive payment from the account, allocate oldest-first or manually as configured, print statement, and prepare a due reminder. The user must confirm any use of advance credit.

## Procedures

Procedure entries include service, clinician, date/time, quantity, notes, outcome/clinical details where configured, stock consumption preview, and charge behavior. Clinical record and financial/stock postings are linked but retain separate permissions and append-only histories.

## Refunds and corrections

Require original reference, amount, method, reason, and permission. Validate refundable balance. Commit refund, allocation reversal, ledger, cash movement, invoice status, and audit atomically.

## Printing

Invoices/receipts use customer clinic branding, configurable A4/A5/thermal layouts, payment breakdown, due/advance state, and unambiguous copy labels. EagleNest product branding remains separate and appears only where configured by the commercial product policy.
