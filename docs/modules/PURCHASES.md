# Purchases

Purchases register supplier acquisitions and the inventory movements generated when they are confirmed.

## API

Base path: `/api/purchases`.

| Method | Path | Purpose |
|---|---|---|
| POST | `/` | Create a purchase draft |
| GET | `/` | List purchases |
| GET | `/products` | List products available for purchase lines |
| GET | `/{id}` | Read purchase details |
| PUT | `/{id}` | Update a draft |
| PUT | `/{id}/fabricate` | Mark the purchase as being manufactured |
| PUT | `/{id}/send` | Mark the purchase as sent by the supplier |
| PUT | `/{id}/receive` | Mark the purchase as being received |
| PUT | `/{id}/confirm` | Confirm and apply stock |
| PUT | `/{id}/cancel` | Cancel an eligible purchase |
| DELETE | `/{id}` | Delete an eligible draft |

## Fulfillment states

`status` drives both the document lifecycle and the settlement lifecycle:

`DRAFT` → `MANUFACTURING` → `SENT` → `RECEIVING` → `CONFIRMED` → `PAID` / `PARTIALLY_PAID` / `OVERDUE`

- `DRAFT`, `MANUFACTURING`, `SENT` and `RECEIVING` are pre-reception states. They are excluded from
  payables and expenses because stock has not been received yet.
- `CONFIRMED` is the inventory boundary: stock enters the allocated warehouses on confirmation.
- Cancellation from a received state reverses the stock effect.

## Purchase returns

Base path: `/api/purchase-returns`.

| Method | Path | Purpose |
|---|---|---|
| POST | `/` | Register a supplier return (deducts stock) |
| GET | `/` | List purchase returns |
| GET | `/{id}` | Read a purchase return |
| DELETE | `/{id}` | Delete a return and restore stock |

Rules:

- Only received purchases (`CONFIRMED`, `PAID`, `PARTIALLY_PAID`, `OVERDUE`) can be returned.
- Returned quantity per purchase line cannot exceed the purchased quantity minus what was already returned.
- Allocated quantity must equal the returned quantity on each line.
- The return updates `returned_total` and `return_status` on the purchase and records a
  `PURCHASE_RETURN_EXIT` stock movement per warehouse.

## Reports

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/reports/purchases/inventory/pdf` | Inventory and purchases report (PDF) |
| GET | `/api/reports/purchases/inventory/excel` | Inventory and purchases report (Excel) |

Filters: `warehouseId`, `categoryId`, `search`.

The report has one row per product and warehouse and shows: stock, minimum stock, quantity being
manufactured, sent, being received, confirmed (received) and returned.
