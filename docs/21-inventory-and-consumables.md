# Inventory and Consumables

## Module status

Inventory is optional and can be enabled/disabled under Settings without deleting its data. It supports clinic medicines and consumables; it is not required for the core consultation workflow.

## Dynamic catalogs

Items, categories, units, pack conversions, manufacturers, suppliers, locations, reorder levels, and consumption templates are configurable. Track batches/expiry only when enabled per item.

## Stock ledger

All stock changes create movements: opening, purchase receipt, dispense/sale, procedure consumption, return, transfer, adjustment, damage, expiry, or reversal. Current quantity is derived; never edit a balance cell directly.

## Workflows

- Item setup: code/name/category/unit/batch policy/reorder/price/link to medicine.
- Purchase: supplier, invoice, lines, batches, expiry, quantity/cost; post atomically.
- Dispense/consume: source prescription/procedure, location, batch selection, quantity; preview and confirm.
- Adjustment: counted versus expected, reason, permission, movement.
- Expiry/low stock: filtered actionable lists and dashboard alerts.

## Rules

Negative stock policy is controlled in Settings and permission-gated. FEFO suggestion may choose the earliest valid expiry but requires user visibility. Posted purchases/movements use reversals. Historical costs and batch labels are snapshotted. Units and conversions cannot change when doing so would reinterpret history; create a new version/item instead.

## Reports

Stock on hand, movement ledger, purchase history, expiry, low stock, consumption by procedure/doctor, adjustments, supplier payable (if enabled), and valuation with clearly stated method.
