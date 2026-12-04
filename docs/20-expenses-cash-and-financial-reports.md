# Expenses, Cash, and Financial Reports

## Expense setup

Expense categories, vendors/payees, payment methods, recurrence labels, and optional cost centers are dynamic. Categories can be archived. Default amounts are never hard-coded.

## Expense workflow

Enter date/time, category, amount, payment method/account, payee, reference, description, optional receipt, and doctor/cost-center allocation. Post once; correction uses void/reversal with reason. Draft support is optional and controlled in Settings.

## Cash sessions

Authorized users open a cash session with opening amount, record derived receipts/refunds/expenses plus permitted manual movements, then close with counted cash. The system calculates expected cash and variance. Reopening requires elevated permission and audit reason.

## Financial reports

- Revenue by day/doctor/service/payment method.
- Collections, refunds, discounts, and outstanding dues.
- Expense by category/payee/cost center.
- Cash session/variance.
- Patient ledger and aging.
- Operational net summary: collections or recognized revenue basis must be clearly labeled and configurable only from documented options.

## Reporting rules

Every report shows date basis, clinic timezone, filters, currency, generated time, and generated-by. Drill-down totals reconcile to source events. Voided/reversed records are excluded from current totals but available in audit/detail views.

## Safety

Do not label a simple income-minus-expense number as accounting profit without defined cost/tax/accrual treatment. Use “operational net” by default. Clinical users cannot see financial summaries unless permitted.
