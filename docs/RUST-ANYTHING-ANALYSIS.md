# Rust migration plan: Parsun-Api (Java)

1 package, 1503 source files (70124 lines), 627 test files, 0 UI files, grouped into 815 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 372 | 95 | 348 | 0 |

## Start here

Check runtime dependencies and side effects before porting. Priority combines readiness, loops, tests and size. Test counts show direct runtime imports.

| # | Unit | Status | Next step | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/` | ready | record | 95 | 59 | 83 | 0 | JNI | Hash iteration order (3); Null references (4); Exceptions (1) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/` | caution | review | 253 | 39 | 28 | 36 | JNI | String offsets and slicing (6); Regexes built at runtime (5); Regex features the `regex` crate lacks (4) |

### `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/`

95 lines in 2 files, full import wave 0, priority 59, readiness 83, bridge **JNI**.

- Leaf: imports no other unit.
- Hash iteration order x3: `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:8`, `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:15`, `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityEntityCatalog.java:11`
- Null references x4: `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:24`, `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:28`, `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:52`
- Exceptions x1: `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityEntityCatalog.java:47`

### `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/`

253 lines in 6 files, full import wave 0, priority 39, readiness 28, bridge **JNI**.

- Leaf: imports no other unit.
- 36 test files import it directly.
- Status caution: read its risks before you pick it.
- String offsets and slicing x6: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:24`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:37`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:42`
- Regexes built at runtime x5: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:19`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:47`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:52`
- Regex features the `regex` crate lacks x4: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:4`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:4`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:13`
- Null references x14: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:13`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:40`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:20`
- Reflection and prototypes x8: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:40`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:76`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/UserId.java:41`
- Dynamic typing x4: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:42`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:78`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/UserId.java:43`
- Integer width and overflow x4: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:48`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:84`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/UserId.java:49`
- Exceptions x22: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:14`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:20`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:25`
- Clock and random numbers x1: `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/UserId.java:17`

## Why these picks, and what is left to decide

- `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/`: Pick 1 of 2: priority 59, readiness 83, 95 lines, status ready. Runtime wave 0. Record representative inputs and expected outputs before porting.
  - 2 of 10 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:8`, `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityActionPolicy.java:15`, `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/ActivityEntityCatalog.java:11`.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/`: Pick 2 of 2: priority 39, readiness 28, 253 lines, status caution. Runtime wave 0. Review the flagged boundaries before recording.
  - Check for time or randomness on this path. Pin those inputs before recording.
  - 4 of 5 exports cannot cross the bridge as declared: `bridge` keeps them in the original and says why.
  - Look at `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/UserId.java:17`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:24`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:37`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Password.java:42`, `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/Email.java:19`.

## Order by package

The full import wave includes type-only dependencies. Use the runtime plan under Start here for port order.

### 1. parsun-api (`.`, portable, 627 test files)

| Full import wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `src/main/java/com/parsun/parsun_api/analytics/dashboard/application/dto/response/` | ready | 36 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/create/request/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/ports/in/` | ready | 8 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/update/request/` | ready | 8 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/create/request/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/update/request/` | ready | 8 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/application/dto/request/` | ready | 11 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/application/dto/response/` | ready | 34 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/application/stock/response/` | caution | 20 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/application/transactions/response/` | ready | 13 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/domain/exceptions/` | ready | 7 | 100 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/application/dto/query/model/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/application/dto/response/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/persistence/projections/` | ready | 13 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/create/request/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/ports/in/` | ready | 9 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/update/request/` | ready | 8 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/approve/request/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/pay_customer_debt/request/` | ready | 12 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/pay_invoice/request/` | ready | 14 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/pay_partial_debt/request/` | ready | 14 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/reject/request/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/update/request/` | ready | 13 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/credit/application/ports/in/` | ready | 23 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/credit/domain/services/` | ready | 13 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/application/dto/model/` | ready | 25 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/application/generate_payment_history_report_pdf/use_case/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/application/generate_payment_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/application/dto/model/` | ready | 36 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/application/generate_collections_report_pdf/use_case/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/create/request/` | ready | 11 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/create/services/` | ready | 6 | 100 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/update/request/` | ready | 11 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/persistence/projections/` | ready | 41 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/adjustment/request/` | ready | 11 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/minimum/request/` | ready | 17 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/transfer/request/` | ready | 12 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/advance/request/` | ready | 10 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/ports/in/` | ready | 26 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/refund/request/` | ready | 10 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/dto/response/` | ready | 17 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/exceptions/` | ready | 6 | 100 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/ports/in/` | ready | 24 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/dto/request/` | ready | 19 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/exceptions/` | ready | 18 | 100 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/ports/in/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/dto/response/` | ready | 50 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/exceptions/` | ready | 13 | 100 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/ports/in/` | ready | 14 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/audit/application/dto/response/` | ready | 48 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/audit/domain/exceptions/` | ready | 19 | 100 | JNI | Class inheritance (1); Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/login/request/` | ready | 11 | 100 | JNI | Null references (2); Exceptions (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/application/exceptions/` | ready | 12 | 100 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/domain/exceptions/` | ready | 24 | 100 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/token/application/exceptions/` | ready | 12 | 100 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/token/application/logout/request/` | ready | 8 | 100 | JNI | Null references (1); Exceptions (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/token/application/refresh/request/` | ready | 8 | 100 | JNI | Null references (1); Exceptions (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/password/request/` | ready | 7 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/application/exceptions/` | ready | 24 | 100 | JNI | Class inheritance (4) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/domain/entity/` | ready | 12 | 100 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/domain/services/` | caution | 27 | 100 | JNI | Global and app state (1); Exceptions (3) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/settings/application/update/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/settings/domain/entity/` | caution | 36 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/units/application/update/request/` | ready | 8 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/notifications/domain/valueobjects/` | caution | 18 | 100 | JNI | Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/cancel/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/fulfillment/model/` | ready | 4 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_purchase_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/create/request/` | ready | 12 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/dto/response/` | ready | 10 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/ports/in/` | ready | 22 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/create/request/` | ready | 12 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/dto/response/` | ready | 10 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/cancel/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/confirm/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/duplicate/request/` | ready | 4 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/issue/model/` | ready | 4 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/issue/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/update/request/` | ready | 30 | 100 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/domain/services/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/projections/` | ready | 13 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_invoice_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/create/request/` | ready | 28 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/dto/response/` | ready | 28 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/ports/in/` | ready | 23 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/cancel/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/convert_to_invoice/request/` | ready | 19 | 100 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/convert_to_invoice/response/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/create/request/` | ready | 27 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/update/request/` | ready | 22 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/application/generate_order_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/cancel/request/` | ready | 6 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_invoice/request/` | ready | 19 | 100 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_invoice/response/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_order/response/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/application/generate_quote_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/shared/storage/domain/exceptions/` | ready | 15 | 100 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/dto/response/` | ready | 7 | 99 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/dto/response/` | caution | 70 | 99 | JNI | Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/ports/in/` | ready | 17 | 99 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/dto/response/` | ready | 21 | 99 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/delete/services/` | ready | 7 | 99 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/exceptions/` | ready | 6 | 99 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/application/ports/in/` | ready | 5 | 99 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/email/request/` | ready | 10 | 99 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/domain/exceptions/` | ready | 7 | 99 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/ports/in/` | ready | 22 | 99 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/` | blocked | 9 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/ports/in/` | ready | 15 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/create/request/` | ready | 26 | 98 | JNI | Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/mfa/domain/entity/` | ready | 109 | 98 | JNI | Null references (7) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/domain/valueobjects/` | ready | 17 | 98 | JNI | Exceptions (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/ports/in/` | ready | 15 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/settings/application/dto/response/` | ready | 4 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/units/application/dto/response/` | ready | 12 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/confirm/request/` | ready | 5 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/create/request/` | ready | 37 | 98 | JNI | Null references (3) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/update/request/` | ready | 29 | 98 | JNI | Null references (3) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/domain/valueobjects/` | caution | 39 | 98 | JNI | Exceptions (2); Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/create/request/` | ready | 54 | 98 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/application/dto/model/` | ready | 36 | 98 | JNI | Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/create/request/` | ready | 26 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/application/dto/model/` | ready | 35 | 98 | JNI | Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/shared/storage/domain/services/` | ready | 8 | 98 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/ports/in/` | ready | 55 | 97 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/delete/services/` | ready | 14 | 97 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/ports/in/` | ready | 13 | 97 | JNI | Null references (1) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/exceptions/` | ready | 19 | 97 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/portal/request/` | ready | 6 | 97 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/ports/in/` | ready | 41 | 97 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/dto/request/` | ready | 19 | 97 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/domain/valueobjects/` | caution | 35 | 97 | JNI | Exceptions (2); Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/domain/valueobjects/` | caution | 35 | 97 | JNI | Exceptions (2); Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/domain/valueobjects/` | caution | 41 | 97 | JNI | Exceptions (2); Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/exceptions/` | ready | 21 | 96 | JNI | Class inheritance (3) |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/exceptions/` | ready | 20 | 96 | JNI | Class inheritance (3) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/domain/valueobjects/` | caution | 14 | 95 | JNI | Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/domain/valueobjects/` | ready | 4 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/domain/valueobjects/` | ready | 5 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/services/` | ready | 5 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/domain/entity/` | ready | 11 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/create/request/` | ready | 26 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/persistence/entities/` | ready | 59 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/persistence/entities/` | ready | 59 | 95 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/ports/in/` | ready | 80 | 95 | JNI | Null references (3) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/ports/in/` | ready | 43 | 95 | JNI | Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/persistence/entities/` | ready | 32 | 94 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/dto/query/model/` | ready | 22 | 94 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/queries/model/` | ready | 28 | 94 | JNI | String offsets and slicing (1); Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/domain/valueobjects/` | ready | 23 | 94 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/domain/exceptions/` | ready | 7 | 94 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/dto/response/` | ready | 28 | 94 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/application/dto/response/` | ready | 48 | 94 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/dto/response/` | ready | 57 | 94 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/dto/request/` | ready | 56 | 93 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/ports/in/` | ready | 52 | 93 | JNI | Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/entities/` | ready | 165 | 93 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/dto/response/` | ready | 54 | 92 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/domain/valueobjects/` | caution | 53 | 92 | JNI | Exceptions (2); Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/entities/` | ready | 98 | 92 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/persistence/entities/` | ready | 29 | 92 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/persistence/entities/` | ready | 33 | 92 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/persistence/entities/` | ready | 159 | 92 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/application/exceptions/` | ready | 46 | 91 | JNI | Class inheritance (6) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/exceptions/` | ready | 14 | 91 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/persistence/entities/` | ready | 91 | 91 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/exceptions/` | ready | 12 | 91 | JNI | Class inheritance (2) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/persistence/entities/` | ready | 132 | 91 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/domain/valueobjects/` | caution | 54 | 91 | JNI | Exceptions (2); Clock and random numbers (2) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/domain/exceptions/` | ready | 25 | 91 | JNI | Class inheritance (4) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/dto/response/` | ready | 28 | 90 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/dto/response/` | ready | 49 | 90 | JNI | Null references (3) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/token/domain/valueobjects/` | caution | 48 | 90 | JNI | Null references (3); Reflection and prototypes (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/exceptions/` | ready | 18 | 90 | JNI | Class inheritance (3) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/persistence/entities/` | ready | 50 | 90 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/domain/valueobjects/` | caution | 90 | 90 | JNI | Clock and random numbers (3); Exceptions (2) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/domain/valueobjects/` | caution | 101 | 90 | JNI | Exceptions (5); Clock and random numbers (2) |
| 0 | `src/main/java/com/parsun/parsun_api/shared/application/ports/in/` | ready | 4 | 90 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/dto/response/` | ready | 50 | 89 | JNI | Null references (4) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/entities/` | ready | 179 | 89 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/platform/notifications/application/ports/in/` | caution | 51 | 88 | JNI | Null references (2); Callback-shaped APIs (1) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/dto/response/` | ready | 91 | 88 | JNI | Null references (4) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/entities/` | ready | 66 | 87 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/dto/response/` | ready | 72 | 87 | JNI | Null references (6) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/domain/valueobjects/` | caution | 43 | 86 | JNI | Exceptions (2); Clock and random numbers (1) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/domain/entity/` | caution | 44 | 86 | JNI | Null references (5); Exceptions (3) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/entities/` | ready | 204 | 86 | JNI | Null references (4) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/persistence/entities/` | ready | 221 | 86 | JNI | Null references (4) |
| 0 | `src/main/java/com/parsun/parsun_api/shared/dto/` | caution | 29 | 86 | JNI | Dynamic typing (2); Integer width and overflow (1) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/application/generate_accounts_payable_pdf/use_case/` | blocked | 15 | 85 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/integration/` | blocked | 18 | 85 | JNI | Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/ports/in/` | ready | 184 | 85 | JNI | Null references (3); Exceptions (3) |
| 0 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/persistence/entities/` | ready | 191 | 84 | JNI | - |
| 0 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/dto/model/` | ready | 128 | 84 | JNI | Null references (13) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/notifications/application/activity/services/` | ready | 95 | 83 | JNI | Hash iteration order (3); Null references (4) |
| 0 | `src/main/java/com/parsun/parsun_api/portal/application/dto/request/` | blocked | 204 | 82 | JNI | Null references (2); Exceptions (1) |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/products/domain/valueobjects/` | caution | 97 | 80 | JNI | Null references (6); Reflection and prototypes (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/infrastructure/mail/` | blocked | 76 | 80 | JNI | Null references (2); Class inheritance (1) |
| 0 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/dto/model/` | ready | 112 | 80 | JNI | Callback-shaped APIs (9); Null references (5) |
| 0 | `src/main/java/com/parsun/parsun_api/shared/domain/valueobjects/` | caution | 163 | 80 | JNI | Null references (8); Callback-shaped APIs (1) |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/price_types/domain/entity/` | caution | 81 | 79 | JNI | String offsets and slicing (1); Null references (4) |
| 0 | `src/main/java/com/parsun/parsun_api/sales/quotes/domain/valueobjects/` | caution | 68 | 78 | JNI | Regex features the `regex` crate lacks (2); Regexes built at runtime (1) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/integration/` | blocked | 38 | 75 | JNI | Hash iteration order (1); Null references (2) |
| 0 | `src/main/java/com/parsun/parsun_api/shared/infrastructure/persistence/queries/` | blocked | 126 | 74 | JNI | Null references (5); Callback-shaped APIs (2) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/audit/application/support/services/` | caution | 124 | 71 | JNI | Null references (26); Dynamic typing (7) |
| 0 | `src/main/java/com/parsun/parsun_api/infrastructure/web/` | blocked | 76 | 69 | JNI | String offsets and slicing (3); Null references (3) |
| 0 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/domain/entity/` | caution | 123 | 69 | JNI | String offsets and slicing (2); Null references (5) |
| 0 | `src/main/java/com/parsun/parsun_api/catalog/categories/domain/entity/` | caution | 105 | 68 | JNI | String offsets and slicing (3); Null references (5) |
| 0 | `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/valueobjects/` | caution | 253 | 28 | JNI | String offsets and slicing (6); Regexes built at runtime (5) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/suppliers/domain/valueobjects/` | caution | 442 | 21 | JNI | String offsets and slicing (3); Regex features the `regex` crate lacks (3) |
| 0 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/domain/valueobjects/` | caution | 443 | 20 | JNI | String offsets and slicing (4); Regex features the `regex` crate lacks (3) |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/dto/response/` | ready | 14 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/dto/response/` | caution | 17 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/application/generate_commercial_catalog_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/application/generate_payment_pdf/services/` | ready | 22 | 100 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/services/` | ready | 27 | 100 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/application/generate_accounts_receivable_report_pdf/use_case/` | ready | 8 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/dto/response/` | caution | 35 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_catalog_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_movements_excel/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_movements_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_stock_excel/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_stock_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/get_catalog_report/use_case/` | ready | 7 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/register/request/` | ready | 38 | 100 | JNI | Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/update/request/` | ready | 35 | 100 | JNI | Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/domain/services/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/dto/response/` | caution | 11 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/department/domain/entity/` | ready | 11 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/domain/repository/` | ready | 8 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/settings/domain/repository/` | ready | 6 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_purchase_pdf/services/` | ready | 19 | 100 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_purchases_report_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_invoice_pdf/services/` | ready | 22 | 100 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_invoices_report_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/application/generate_order_pdf/services/` | ready | 17 | 100 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/application/generate_orders_report_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/update/request/` | ready | 11 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/application/generate_quote_pdf/services/` | ready | 17 | 100 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/application/generate_quotes_report_pdf/use_case/` | ready | 5 | 100 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/price_types/domain/repository/` | ready | 16 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/products/application/create/request/` | ready | 40 | 99 | JNI | Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_catalog_excel/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/overdue/use_case/` | ready | 16 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/status/use_case/` | ready | 16 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/register/request/` | ready | 28 | 99 | JNI | Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/update/request/` | ready | 30 | 99 | JNI | Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/suppliers/domain/services/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_inventory_report_excel/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_inventory_report_pdf/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_sales_report_excel/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_sales_report_pdf/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_top_products_report_excel/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_top_products_report_pdf/use_case/` | ready | 5 | 99 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/products/application/update/request/` | ready | 37 | 98 | JNI | Null references (3) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/settings/application/ports/in/` | ready | 7 | 98 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/units/application/ports/in/` | ready | 12 | 98 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/dto/response/` | ready | 46 | 97 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/register/request/` | ready | 45 | 97 | JNI | Null references (7); Exceptions (4) |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/categories/domain/repository/` | ready | 16 | 96 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/persistence/repositories/` | blocked | 27 | 96 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/application/generate_payment_history_report_pdf/services/` | ready | 29 | 96 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/persistence/repositories/` | blocked | 20 | 96 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/audit/application/exceptions/` | ready | 21 | 96 | JNI | Class inheritance (3) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/update/request/` | ready | 70 | 96 | JNI | Null references (7); Exceptions (4) |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/persistence/entities/` | caution | 53 | 95 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/application/generate_collections_report_pdf/services/` | ready | 29 | 95 | JNI | Class inheritance (1); Clock and random numbers (1) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/domain/repository/` | ready | 14 | 95 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/units/domain/entity/` | caution | 54 | 95 | JNI | Hash iteration order (1); Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/domain/repository/` | ready | 23 | 94 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/persistence/repositories/` | blocked | 27 | 94 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/entities/` | caution | 49 | 93 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/products/application/ports/in/` | ready | 79 | 93 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/repositories/` | blocked | 92 | 93 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/movements/model/` | ready | 33 | 93 | JNI | String offsets and slicing (1); Null references (3) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/infrastructure/security/` | blocked | 19 | 93 | JNI | Class inheritance (1); Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/application/products/use_case/` | ready | 43 | 93 | JNI | Callback-shaped APIs (3) |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/persistence/entities/` | caution | 68 | 92 | JNI | Null references (1); Clock and random numbers (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/domain/exceptions/` | ready | 22 | 92 | JNI | Class inheritance (3) |
| 1 | `src/main/java/com/parsun/parsun_api/shared/domain/services/` | caution | 23 | 92 | JNI | Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/analytics/dashboard/application/summary/use_case/` | blocked | 45 | 91 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/customer_invoices/use_case/` | blocked | 20 | 91 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/summary/use_case/` | blocked | 15 | 91 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/persistence/entities/` | caution | 49 | 91 | JNI | Null references (1); Clock and random numbers (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/persistence/repositories/` | blocked | 73 | 91 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/persistence/repositories/` | blocked | 73 | 91 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/infrastructure/web/` | blocked | 33 | 90 | JNI | Clock and random numbers (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/web/` | blocked | 49 | 90 | JNI | Clock and random numbers (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/payment_history/use_case/` | blocked | 27 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/persistence/repositories/` | blocked | 242 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/repositories/` | blocked | 8 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/domain/entity/` | ready | 23 | 90 | JNI | Null references (3) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/persistence/repositories/` | blocked | 8 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/persistence/repositories/` | blocked | 12 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/persistence/repositories/` | blocked | 20 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/domain/exceptions/` | ready | 28 | 90 | JNI | Class inheritance (3) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/repositories/` | blocked | 13 | 90 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/services/` | blocked | 56 | 89 | JNI | Class inheritance (1); Exceptions (3) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/domain/entity/` | caution | 28 | 89 | JNI | Hash iteration order (2); Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/persistence/repositories/` | blocked | 137 | 89 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/customer_debt/use_case/` | blocked | 46 | 88 | JNI | Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/integration/` | blocked | 43 | 88 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/integration/` | blocked | 43 | 88 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/persistence/repositories/` | blocked | 85 | 87 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/integration/` | blocked | 15 | 86 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/warehouses/use_case/` | blocked | 21 | 86 | JNI | Callback-shaped APIs (3) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/summary/use_case/` | blocked | 14 | 85 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/supplier_purchases/use_case/` | blocked | 19 | 85 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/integration/` | blocked | 19 | 85 | JNI | Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/products/use_case/` | blocked | 39 | 85 | JNI | Callback-shaped APIs (2); Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/payment_history/use_case/` | blocked | 23 | 84 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/domain/entity/` | caution | 111 | 84 | JNI | Reflection and prototypes (2); Dynamic typing (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/domain/entity/` | caution | 111 | 84 | JNI | Reflection and prototypes (2); Dynamic typing (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/ports/in/` | ready | 162 | 84 | JNI | Null references (4); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/repositories/` | blocked | 209 | 84 | JNI | Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/integration/` | blocked | 25 | 83 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/integration/` | blocked | 28 | 83 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/infrastructure/integration/` | blocked | 35 | 83 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/repositories/` | blocked | 134 | 83 | JNI | Hash iteration order (1) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/persistence/repositories/` | blocked | 155 | 83 | JNI | Hash iteration order (1) |
| 1 | `src/main/java/com/parsun/parsun_api/shared/infrastructure/pagination/` | blocked | 12 | 83 | JNI | - |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/integration/` | blocked | 28 | 82 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/mfa/infrastructure/persistence/adapters/` | blocked | 57 | 82 | JNI | Null references (5); Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/integration/` | blocked | 45 | 81 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/customer_debt/use_case/` | blocked | 40 | 80 | JNI | Null references (1) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/domain/entity/` | caution | 94 | 80 | JNI | Reflection and prototypes (2); Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/domain/valueobjects/` | caution | 100 | 80 | JNI | String offsets and slicing (2); Callback-shaped APIs (3) |
| 1 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/domain/entity/` | caution | 252 | 77 | JNI | Null references (12); Exceptions (8) |
| 1 | `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/web/` | blocked | 66 | 77 | JNI | Hash iteration order (1); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/audit/domain/valueobjects/` | caution | 126 | 75 | JNI | Hash iteration order (2); Null references (15) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/infrastructure/persistence/adapters/` | blocked | 71 | 75 | JNI | Null references (4); Callback-shaped APIs (2) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/products/use_case/` | blocked | 68 | 75 | JNI | Hash iteration order (1); Callback-shaped APIs (6) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/balance/use_case/` | blocked | 115 | 74 | JNI | Null references (6); Callback-shaped APIs (1) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/domain/entity/` | caution | 188 | 74 | JNI | Reflection and prototypes (4); Dynamic typing (2) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/token/domain/entity/` | ready | 140 | 74 | JNI | Null references (8); Reflection and prototypes (2) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/persistence/adapters/` | blocked | 153 | 73 | JNI | Callback-shaped APIs (3); Null references (2) |
| 1 | `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/images/` | blocked | 131 | 73 | JNI | Null references (4); Dynamic typing (3) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/domain/entity/` | caution | 280 | 72 | JNI | Null references (4); Exceptions (12) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/domain/entity/` | caution | 222 | 72 | JNI | Callback-shaped APIs (4); Null references (3) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/entity/` | ready | 197 | 70 | JNI | Null references (11); Reflection and prototypes (2) |
| 1 | `src/main/java/com/parsun/parsun_api/platform/notifications/domain/entity/` | caution | 190 | 69 | JNI | Hash iteration order (4); Null references (11) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/orders/domain/entity/` | caution | 400 | 68 | JNI | Null references (17); Callback-shaped APIs (2) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/domain/entity/` | caution | 317 | 65 | JNI | Null references (7); Reflection and prototypes (6) |
| 1 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/domain/entity/` | caution | 397 | 64 | JNI | Null references (15); Reflection and prototypes (2) |
| 1 | `src/main/java/com/parsun/parsun_api/procurement/purchases/domain/entity/` | caution | 510 | 64 | JNI | Null references (23); Callback-shaped APIs (2) |
| 1 | `src/main/java/com/parsun/parsun_api/sales/quotes/domain/entity/` | caution | 495 | 63 | JNI | Null references (30); Callback-shaped APIs (4) |
| 1 | `src/main/java/com/parsun/parsun_api/catalog/products/domain/entity/` | caution | 292 | 60 | JNI | String offsets and slicing (2); Null references (21) |
| 1 | `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/adapters/` | ready | 223 | 56 | JNI | String offsets and slicing (8); Null references (8) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/suppliers/domain/entity/` | caution | 411 | 52 | JNI | Null references (24); Reflection and prototypes (8) |
| 1 | `src/main/java/com/parsun/parsun_api/analytics/dashboard/infrastructure/persistence/queries/` | blocked | 352 | 50 | JNI | Hash iteration order (3); Null references (17) |
| 1 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/domain/entity/` | caution | 460 | 47 | JNI | Null references (29); Reflection and prototypes (8) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/mappers/` | ready | 19 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/queries/services/` | ready | 16 | 100 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/queries/services/` | ready | 16 | 100 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/application/generate_commercial_catalog_pdf/services/` | ready | 25 | 100 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/mappers/` | caution | 23 | 100 | JNI | Callback-shaped APIs (1) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/persistence/mappers/` | caution | 25 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/mappers/` | caution | 80 | 100 | JNI | Null references (6) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/persistence/mappers/` | caution | 68 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/application/generate_accounts_receivable_report_pdf/services/` | ready | 55 | 100 | JNI | Class inheritance (1); Clock and random numbers (1) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/mappers/` | caution | 23 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/persistence/mappers/` | caution | 76 | 100 | JNI | Null references (1); Exceptions (2) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/register/response/` | ready | 26 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/queries/services/` | ready | 22 | 100 | JNI | Hash iteration order (1); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/company/units/domain/repository/` | ready | 6 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/notifications/domain/repository/` | ready | 27 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/persistence/mappers/` | caution | 43 | 100 | JNI | Exceptions (2) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/persistence/mappers/` | caution | 31 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/persistence/mappers/` | caution | 31 | 100 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/mappers/` | caution | 98 | 100 | JNI | Callback-shaped APIs (4) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/mappers/` | caution | 16 | 99 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/mappers/` | caution | 16 | 99 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/domain/repository/` | ready | 20 | 99 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/persistence/mappers/` | ready | 110 | 99 | JNI | Callback-shaped APIs (4) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/domain/repository/` | ready | 17 | 98 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/queries/services/` | ready | 20 | 98 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/mappers/` | ready | 59 | 98 | JNI | Callback-shaped APIs (3) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/suppliers/domain/repository/` | ready | 19 | 98 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/token/domain/repository/` | ready | 15 | 98 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/portal/application/dto/response/` | ready | 293 | 98 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/persistence/repositories/` | blocked | 24 | 96 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_catalog_pdf/services/` | ready | 27 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_movements_excel/services/` | ready | 24 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_movements_pdf/services/` | ready | 24 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_stock_excel/services/` | ready | 23 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_stock_pdf/services/` | ready | 21 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/get_catalog_report/services/` | ready | 18 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/persistence/repositories/` | blocked | 15 | 96 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/domain/services/` | ready | 25 | 96 | JNI | Null references (2); Exceptions (2) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/token/domain/services/` | ready | 22 | 96 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/persistence/mappers/` | caution | 113 | 96 | JNI | Callback-shaped APIs (4); Null references (4) |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_inventory_report_excel/services/` | ready | 21 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_inventory_report_pdf/services/` | ready | 21 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/domain/repository/` | ready | 23 | 96 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_sales_report_excel/services/` | ready | 20 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_sales_report_pdf/services/` | ready | 20 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_top_products_report_excel/services/` | ready | 21 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_top_products_report_pdf/services/` | ready | 21 | 96 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/mappers/` | caution | 16 | 95 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/persistence/repositories/` | blocked | 53 | 95 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/domain/repository/` | ready | 14 | 95 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/company/settings/application/get/use_case/` | blocked | 32 | 95 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/repositories/` | blocked | 23 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/products/domain/repository/` | ready | 25 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/domain/repository/` | ready | 38 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/domain/repository/` | ready | 43 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/user/domain/repository/` | ready | 25 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/domain/repository/` | ready | 25 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/application/generate_purchases_report_pdf/services/` | ready | 22 | 94 | JNI | Class inheritance (1); Null references (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/domain/repository/` | ready | 23 | 94 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/application/generate_orders_report_pdf/services/` | ready | 21 | 94 | JNI | Class inheritance (1); Null references (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/application/generate_quotes_report_pdf/services/` | ready | 21 | 94 | JNI | Class inheritance (1); Null references (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/queries/use_case/` | ready | 64 | 93 | JNI | Hash iteration order (2); Callback-shaped APIs (5) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/domain/repository/` | ready | 36 | 92 | JNI | Null references (1) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/dto/response/` | caution | 44 | 92 | JNI | Null references (7) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/domain/repository/` | ready | 18 | 92 | JNI | Callback-shaped APIs (1) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/persistence/entities/` | ready | 36 | 92 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/domain/repository/` | ready | 20 | 92 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/web/` | blocked | 36 | 91 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/mappers/` | caution | 35 | 91 | JNI | Null references (2) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/infrastructure/web/` | blocked | 37 | 91 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/platform/audit/application/record/model/` | caution | 58 | 91 | JNI | Hash iteration order (2); Null references (8) |
| 2 | `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/config/` | blocked | 32 | 91 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/analytics/dashboard/infrastructure/web/` | blocked | 67 | 90 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/queries/use_case/` | ready | 68 | 90 | JNI | Hash iteration order (2); Callback-shaped APIs (4) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/queries/` | blocked | 16 | 90 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/web/` | blocked | 52 | 90 | JNI | Clock and random numbers (2) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/application/generate_catalog_excel/services/` | ready | 48 | 90 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/dto/response/` | caution | 65 | 90 | JNI | Null references (3) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/audit/domain/entity/` | ready | 49 | 90 | JNI | Hash iteration order (1); Null references (3) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/dto/response/` | caution | 59 | 90 | JNI | Null references (9) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/orders/domain/repository/` | ready | 29 | 90 | JNI | Hash iteration order (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/web/` | blocked | 54 | 90 | JNI | Clock and random numbers (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/quotes/domain/repository/` | ready | 42 | 90 | JNI | Hash iteration order (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/web/` | blocked | 54 | 90 | JNI | Clock and random numbers (1) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/movements/response/` | caution | 93 | 89 | JNI | Null references (13) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/persistence/entities/` | caution | 145 | 89 | JNI | Null references (2); Exceptions (5) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/integration/` | blocked | 30 | 89 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/application/generate_invoices_report_pdf/services/` | ready | 33 | 89 | JNI | Division and modulo (2); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/infrastructure/web/` | blocked | 85 | 88 | JNI | Null references (1) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/domain/repository/` | ready | 31 | 88 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/web/` | blocked | 113 | 88 | JNI | Clock and random numbers (3) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/infrastructure/config/` | blocked | 37 | 87 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/config/` | blocked | 51 | 87 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/web/` | blocked | 199 | 87 | JNI | - |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/web/` | blocked | 100 | 86 | JNI | Null references (2) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/company/infrastructure/persistence/adapters/` | blocked | 60 | 86 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/web/` | blocked | 157 | 86 | JNI | Clock and random numbers (5) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/integration/` | blocked | 23 | 85 | JNI | Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/products/application/mappers/` | ready | 74 | 85 | JNI | Null references (10); Callback-shaped APIs (3) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/integration/` | blocked | 52 | 85 | JNI | Callback-shaped APIs (3); Class inheritance (2) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/persistence/adapters/` | blocked | 39 | 84 | JNI | Callback-shaped APIs (3); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/mappers/` | caution | 71 | 84 | JNI | Null references (5); Callback-shaped APIs (3) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/credit/infrastructure/integration/` | blocked | 97 | 83 | JNI | Class inheritance (4); Callback-shaped APIs (2) |
| 2 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/entities/` | caution | 153 | 83 | JNI | Null references (4); Clock and random numbers (2) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/queries/` | blocked | 20 | 83 | JNI | Hash iteration order (2); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/queries/` | blocked | 20 | 83 | JNI | Hash iteration order (2); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/queries/` | blocked | 20 | 83 | JNI | Hash iteration order (2); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/mappers/` | caution | 81 | 82 | JNI | Hash iteration order (1); Callback-shaped APIs (6) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/persistence/entities/` | caution | 275 | 81 | JNI | Callback-shaped APIs (12); Clock and random numbers (1) |
| 2 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/persistence/entities/` | caution | 261 | 81 | JNI | Callback-shaped APIs (12); Clock and random numbers (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/integration/` | blocked | 45 | 81 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/mappers/` | blocked | 70 | 80 | JNI | Null references (5); Callback-shaped APIs (3) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/persistence/entities/` | caution | 140 | 79 | JNI | Null references (5); Reflection and prototypes (2) |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/mappers/` | caution | 137 | 79 | JNI | Hash iteration order (1); Null references (13) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/integration/` | blocked | 34 | 78 | JNI | Hash iteration order (1); Callback-shaped APIs (2) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/integration/` | blocked | 196 | 77 | JNI | Callback-shaped APIs (8); Class inheritance (6) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/orders/application/mappers/` | caution | 110 | 71 | JNI | Hash iteration order (4); Null references (7) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/entities/` | caution | 234 | 70 | JNI | Hash iteration order (2); Callback-shaped APIs (6) |
| 2 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/integration/` | blocked | 47 | 68 | JNI | Hash iteration order (5); Class inheritance (1) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/integration/` | blocked | 192 | 67 | JNI | Callback-shaped APIs (11); Class inheritance (6) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/persistence/adapters/` | ready | 133 | 65 | JNI | Hash iteration order (3); Callback-shaped APIs (11) |
| 2 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/integration/` | blocked | 283 | 61 | JNI | Callback-shaped APIs (10); Class inheritance (8) |
| 2 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/domain/entity/` | caution | 587 | 59 | JNI | Null references (19); Callback-shaped APIs (10) |
| 2 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/domain/services/` | caution | 440 | 58 | JNI | Hash iteration order (7); Callback-shaped APIs (17) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/infrastructure/persistence/adapters/` | blocked | 403 | 32 | JNI | String offsets and slicing (2); Dynamic typing (37) |
| 2 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/persistence/adapters/` | blocked | 641 | 18 | JNI | String offsets and slicing (2); Null references (62) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/entry/request/` | ready | 9 | 100 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/exit/request/` | ready | 9 | 100 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/services/` | ready | 16 | 100 | JNI | Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/services/` | ready | 16 | 100 | JNI | Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/audit/domain/repository/` | ready | 5 | 100 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/mappers/` | ready | 36 | 100 | JNI | Null references (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/application/services/` | ready | 29 | 100 | JNI | Callback-shaped APIs (2); Null references (1) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/products/application/stock/use_case/` | ready | 22 | 99 | JNI | Callback-shaped APIs (2) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/role/domain/entity/` | ready | 42 | 98 | JNI | Callback-shaped APIs (2) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/list/use_case/` | ready | 32 | 97 | JNI | Callback-shaped APIs (2) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/mappers/` | ready | 65 | 97 | JNI | Callback-shaped APIs (3) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/queries/services/` | ready | 30 | 96 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/list/use_case/` | ready | 36 | 96 | JNI | Callback-shaped APIs (2); Null references (2) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/persistence/repositories/` | blocked | 24 | 96 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/persistence/repositories/` | blocked | 20 | 96 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/mappers/` | caution | 116 | 96 | JNI | Callback-shaped APIs (4); Null references (4) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/persistence/repositories/` | blocked | 47 | 95 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/persistence/repositories/` | blocked | 38 | 94 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/minimum/use_case/` | blocked | 25 | 94 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/products/application/queries/services/` | ready | 67 | 93 | JNI | Null references (8); Callback-shaped APIs (3) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/persistence/repositories/` | blocked | 67 | 93 | JNI | Null references (1) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/config/` | blocked | 14 | 92 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/config/` | blocked | 14 | 92 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/platform/audit/application/ports/in/` | ready | 40 | 92 | JNI | Callback-shaped APIs (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/mappers/` | blocked | 16 | 92 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/mappers/` | blocked | 16 | 92 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/repositories/` | blocked | 165 | 91 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/persistence/repositories/` | blocked | 159 | 91 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/token/application/logout/use_case/` | blocked | 23 | 91 | JNI | Callback-shaped APIs (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/persistence/repositories/` | blocked | 24 | 90 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/queries/services/` | ready | 44 | 90 | JNI | Regexes built at runtime (1); Callback-shaped APIs (3) |
| 3 | `src/main/java/com/parsun/parsun_api/portal/application/operations/mappers/` | caution | 227 | 90 | JNI | Callback-shaped APIs (4); Null references (2) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/get/use_case/` | ready | 38 | 90 | JNI | Hash iteration order (1); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/list/use_case/` | ready | 111 | 89 | JNI | Callback-shaped APIs (12); Null references (5) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/queries/use_case/` | ready | 67 | 88 | JNI | Null references (7); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/repositories/` | blocked | 107 | 88 | JNI | - |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/queries/use_case/` | blocked | 68 | 87 | JNI | Callback-shaped APIs (3) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/invoices/services/` | blocked | 85 | 87 | JNI | Null references (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/purchases/services/` | blocked | 63 | 87 | JNI | Null references (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/returns/services/` | blocked | 63 | 87 | JNI | Null references (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/get/use_case/` | blocked | 36 | 87 | JNI | Callback-shaped APIs (3); Null references (2) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/domain/repository/` | ready | 75 | 87 | JNI | Null references (3); Callback-shaped APIs (1) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/queries/services/` | blocked | 29 | 86 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/domain/services/` | ready | 115 | 86 | JNI | Callback-shaped APIs (7); Exceptions (4) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/delete/use_case/` | blocked | 25 | 86 | JNI | Callback-shaped APIs (1); Exceptions (1) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/reject/use_case/` | blocked | 24 | 86 | JNI | Callback-shaped APIs (1) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/deduction/services/` | blocked | 26 | 86 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/audit/application/mappers/` | ready | 37 | 86 | JNI | Null references (4); Callback-shaped APIs (2) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/get/use_case/` | ready | 53 | 86 | JNI | Hash iteration order (4); Callback-shaped APIs (7) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/persistence/adapters/` | blocked | 70 | 85 | JNI | Hash iteration order (1); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/add/use_case/` | blocked | 54 | 85 | JNI | Callback-shaped APIs (1); Null references (1) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/consume/use_case/` | blocked | 56 | 85 | JNI | Callback-shaped APIs (1); Null references (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/integration/` | ready | 131 | 85 | JNI | Null references (4); Class inheritance (3) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/issue/validation/` | blocked | 63 | 85 | JNI | Null references (3); Exceptions (3) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/persistence/adapters/` | blocked | 52 | 84 | JNI | Callback-shaped APIs (3); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/token/application/refresh/use_case/` | blocked | 59 | 84 | JNI | Callback-shaped APIs (2); Exceptions (2) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/queries/` | blocked | 24 | 83 | JNI | Hash iteration order (1); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/queries/use_case/` | blocked | 62 | 83 | JNI | Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/company/units/application/get/use_case/` | blocked | 59 | 83 | JNI | Callback-shaped APIs (6); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/services/` | ready | 36 | 83 | JNI | Hash iteration order (2); Callback-shaped APIs (7) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/orders/application/get/use_case/` | ready | 69 | 83 | JNI | Hash iteration order (3); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/portal/use_case/` | blocked | 29 | 82 | JNI | Callback-shaped APIs (1) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/providerreturns/services/` | blocked | 66 | 81 | JNI | Null references (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/persistence/adapters/` | blocked | 59 | 81 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/queries/services/` | blocked | 34 | 81 | JNI | Callback-shaped APIs (3); Null references (3) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/queries/use_case/` | blocked | 78 | 80 | JNI | Hash iteration order (1); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/queries/use_case/` | blocked | 75 | 80 | JNI | Hash iteration order (2); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/services/` | ready | 38 | 80 | JNI | Hash iteration order (1); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/get/use_case/` | blocked | 33 | 80 | JNI | Hash iteration order (1); Null references (6) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/get/use_case/` | blocked | 32 | 80 | JNI | Hash iteration order (1); Null references (6) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/persistence/adapters/` | blocked | 57 | 79 | JNI | Callback-shaped APIs (5); Null references (2) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/integration/` | blocked | 63 | 79 | JNI | Callback-shaped APIs (3); Class inheritance (2) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/credit/application/services/` | ready | 118 | 78 | JNI | Hash iteration order (2); Callback-shaped APIs (10) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/movements/use_case/` | blocked | 71 | 78 | JNI | Callback-shaped APIs (5); Null references (5) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/queries/services/` | blocked | 122 | 78 | JNI | Callback-shaped APIs (8); Class inheritance (4) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/integration/` | blocked | 55 | 78 | JNI | Class inheritance (2); Callback-shaped APIs (2) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/queries/services/` | blocked | 52 | 78 | JNI | Hash iteration order (1); Class inheritance (2) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/queries/services/` | blocked | 52 | 78 | JNI | Hash iteration order (1); Class inheritance (2) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/orders/application/list/use_case/` | ready | 92 | 78 | JNI | Hash iteration order (2); Null references (6) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/queries/use_case/` | blocked | 88 | 77 | JNI | Hash iteration order (2); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/persistence/adapters/` | blocked | 73 | 76 | JNI | Hash iteration order (1); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/adapters/` | blocked | 76 | 76 | JNI | Hash iteration order (1); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/services/` | blocked | 89 | 76 | JNI | Callback-shaped APIs (1); Exceptions (1) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/persistence/adapters/` | blocked | 129 | 75 | JNI | Callback-shaped APIs (5); Null references (4) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/list/use_case/` | ready | 100 | 75 | JNI | Hash iteration order (3); Null references (7) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/services/` | blocked | 38 | 74 | JNI | Hash iteration order (1); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/integration/` | blocked | 68 | 73 | JNI | Hash iteration order (1); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/queries/services/` | ready | 151 | 72 | JNI | Hash iteration order (5); Callback-shaped APIs (12) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/list/use_case/` | blocked | 68 | 72 | JNI | Hash iteration order (2); Null references (12) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/list/use_case/` | blocked | 67 | 72 | JNI | Hash iteration order (2); Null references (12) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/orders/application/create/from_quote/services/` | blocked | 50 | 72 | JNI | Null references (5); Callback-shaped APIs (4) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/products/application/transactions/use_case/` | blocked | 98 | 71 | JNI | Hash iteration order (1); Callback-shaped APIs (9) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/persistence/adapters/` | blocked | 155 | 70 | JNI | Hash iteration order (2); Callback-shaped APIs (15) |
| 3 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/persistence/adapters/` | blocked | 99 | 69 | JNI | Hash iteration order (5); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/application/services/` | blocked | 122 | 68 | JNI | Callback-shaped APIs (4); Null references (3) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/integration/` | blocked | 97 | 68 | JNI | Hash iteration order (1); Callback-shaped APIs (6) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/adapters/` | blocked | 164 | 66 | JNI | Hash iteration order (3); Callback-shaped APIs (20) |
| 3 | `src/main/java/com/parsun/parsun_api/catalog/products/application/queries/use_case/` | blocked | 126 | 65 | JNI | Hash iteration order (4); Callback-shaped APIs (14) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/integration/` | blocked | 162 | 65 | JNI | Callback-shaped APIs (8); Null references (8) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/config/` | blocked | 164 | 65 | JNI | Null references (11); Division and modulo (2) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/persistence/adapters/` | blocked | 137 | 65 | JNI | Hash iteration order (4); Callback-shaped APIs (7) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/mfa/application/services/` | blocked | 200 | 64 | JNI | String offsets and slicing (1); Regexes built at runtime (1) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/persistence/adapters/` | blocked | 118 | 64 | JNI | Hash iteration order (2); Null references (10) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/persistence/adapters/` | blocked | 118 | 64 | JNI | Hash iteration order (2); Null references (10) |
| 3 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/adapters/` | blocked | 164 | 62 | JNI | Hash iteration order (1); Callback-shaped APIs (7) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/mappers/` | caution | 152 | 61 | JNI | Hash iteration order (7); Null references (12) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/integration/` | blocked | 287 | 60 | JNI | Hash iteration order (1); Null references (15) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/security/` | blocked | 151 | 59 | JNI | String offsets and slicing (2); Hash iteration order (2) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/persistence/adapters/` | blocked | 215 | 59 | JNI | Hash iteration order (4); Callback-shaped APIs (28) |
| 3 | `src/main/java/com/parsun/parsun_api/shared/infrastructure/i18n/` | blocked | 197 | 53 | JNI | String offsets and slicing (2); Null references (6) |
| 3 | `src/main/java/com/parsun/parsun_api/infrastructure/seed/` | blocked | 396 | 49 | JNI | Hash iteration order (2); Callback-shaped APIs (5) |
| 3 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/persistence/adapters/` | blocked | 262 | 49 | JNI | Hash iteration order (1); Null references (14) |
| 3 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/adapters/` | blocked | 307 | 46 | JNI | Hash iteration order (1); Null references (23) |
| 3 | `src/main/java/com/parsun/parsun_api/platform/notifications/application/services/` | blocked | 426 | 41 | JNI | String offsets and slicing (4); Hash iteration order (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/delete/use_case/` | ready | 29 | 100 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/get/use_case/` | ready | 26 | 100 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/list/use_case/` | ready | 36 | 100 | JNI | Callback-shaped APIs (2) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/queries/services/` | ready | 47 | 100 | JNI | Callback-shaped APIs (3); Class inheritance (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/queries/services/` | ready | 46 | 100 | JNI | Callback-shaped APIs (3); Class inheritance (1) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/credit/infrastructure/config/` | blocked | 15 | 98 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/get/use_case/` | ready | 24 | 98 | JNI | Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/list/use_case/` | ready | 32 | 98 | JNI | Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/config/` | blocked | 14 | 98 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/config/` | blocked | 14 | 98 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/config/` | blocked | 57 | 97 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/platform/audit/application/get_filter_options/use_case/` | ready | 20 | 97 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/delete/use_case/` | ready | 31 | 97 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/reject/use_case/` | ready | 49 | 96 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/company/settings/application/update/use_case/` | blocked | 29 | 96 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/adapters/` | blocked | 23 | 95 | JNI | Class inheritance (1) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/queries/services/` | ready | 74 | 95 | JNI | Hash iteration order (1); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/update/use_case/` | ready | 50 | 94 | JNI | Null references (6); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/delete/use_case/` | ready | 40 | 94 | JNI | Callback-shaped APIs (2); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/services/` | ready | 32 | 93 | JNI | Callback-shaped APIs (2); Class inheritance (1) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/web/` | blocked | 45 | 93 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/mfa/infrastructure/web/` | blocked | 71 | 92 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/config/` | blocked | 14 | 92 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/fulfillment/use_case/` | ready | 45 | 92 | JNI | Callback-shaped APIs (1); Null references (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/cancel/use_case/` | ready | 44 | 92 | JNI | Null references (4); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/shared/infrastructure/format/` | caution | 42 | 92 | JNI | Null references (2); Dynamic typing (1) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/config/` | blocked | 124 | 91 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/get/use_case/` | blocked | 25 | 91 | JNI | Callback-shaped APIs (2) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/create/use_case/` | blocked | 39 | 90 | JNI | Null references (2); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/create/use_case/` | blocked | 35 | 90 | JNI | Null references (2); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/create/use_case/` | blocked | 37 | 90 | JNI | Null references (2); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/delete/use_case/` | blocked | 36 | 90 | JNI | Null references (2); Exceptions (2) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/cancel/use_case/` | ready | 62 | 90 | JNI | Callback-shaped APIs (3); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/convert_to_invoice/use_case/` | ready | 69 | 90 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/delete/use_case/` | ready | 45 | 90 | JNI | Callback-shaped APIs (3); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/advance/use_case/` | blocked | 37 | 89 | JNI | Null references (4) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/refund/use_case/` | blocked | 37 | 89 | JNI | Null references (4) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/revoke/use_case/` | blocked | 33 | 89 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/register/use_case/` | blocked | 71 | 89 | JNI | Null references (2); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/company/units/application/update/use_case/` | blocked | 45 | 89 | JNI | Hash iteration order (1); Null references (1) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/persistence/adapters/` | ready | 40 | 88 | JNI | Null references (6); Class inheritance (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/create/use_case/` | blocked | 40 | 88 | JNI | Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/approve/use_case/` | ready | 85 | 88 | JNI | Null references (4); Callback-shaped APIs (2) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/delete/use_case/` | blocked | 35 | 88 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/update/use_case/` | blocked | 45 | 88 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/update/use_case/` | blocked | 52 | 87 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/update/use_case/` | blocked | 47 | 87 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/application/delete/use_case/` | blocked | 36 | 87 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/integration/` | ready | 52 | 87 | JNI | Callback-shaped APIs (3); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/infrastructure/web/` | blocked | 42 | 87 | JNI | - |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/approve/use_case/` | blocked | 30 | 86 | JNI | Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/delete/use_case/` | blocked | 42 | 86 | JNI | Null references (2); Exceptions (2) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/config/` | blocked | 55 | 86 | JNI | Regexes built at runtime (1); Null references (3) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/pay_supplier_debt/use_case/` | blocked | 39 | 85 | JNI | Null references (1); Clock and random numbers (2) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/grant/use_case/` | blocked | 54 | 85 | JNI | Callback-shaped APIs (1); Null references (1) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/create/use_case/` | ready | 96 | 85 | JNI | Callback-shaped APIs (5); Null references (5) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/delete/use_case/` | ready | 64 | 85 | JNI | Callback-shaped APIs (2); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/cancel/use_case/` | ready | 79 | 85 | JNI | Null references (4); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/categories/application/delete/use_case/` | blocked | 41 | 84 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/price_types/application/delete/use_case/` | blocked | 40 | 84 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/create/use_case/` | blocked | 43 | 84 | JNI | Null references (2); Clock and random numbers (2) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/services/` | blocked | 48 | 84 | JNI | Class inheritance (2); Null references (1) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/register/use_case/` | blocked | 66 | 84 | JNI | Null references (4); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/create/use_case/` | ready | 118 | 84 | JNI | Callback-shaped APIs (7); Null references (4) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/confirm/use_case/` | ready | 69 | 84 | JNI | Callback-shaped APIs (4); Null references (4) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/update/use_case/` | ready | 87 | 84 | JNI | Callback-shaped APIs (5); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/delete/use_case/` | blocked | 42 | 83 | JNI | Null references (2); Exceptions (2) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/pay_invoice/use_case/` | ready | 118 | 83 | JNI | Null references (10); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/update/use_case/` | ready | 95 | 83 | JNI | Null references (12); Callback-shaped APIs (4) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/orders/application/create/use_case/` | ready | 112 | 83 | JNI | Callback-shaped APIs (5); Null references (2) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/toggle/use_case/` | blocked | 47 | 82 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/create/use_case/` | ready | 99 | 82 | JNI | Null references (5); Callback-shaped APIs (2) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/adjustment/use_case/` | blocked | 69 | 82 | JNI | Null references (4); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/integration/` | blocked | 38 | 82 | JNI | Class inheritance (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/login/use_case/` | blocked | 62 | 82 | JNI | Regexes built at runtime (1); Null references (3) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/delete/use_case/` | blocked | 47 | 82 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/delete/use_case/` | blocked | 41 | 82 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/delete/use_case/` | blocked | 41 | 82 | JNI | Null references (2); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/update/use_case/` | blocked | 53 | 81 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/list/use_case/` | blocked | 72 | 81 | JNI | Hash iteration order (1); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/aspect/` | blocked | 53 | 81 | JNI | Null references (6) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/password/use_case/` | blocked | 76 | 81 | JNI | Regexes built at runtime (1); Null references (4) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/create/use_case/` | blocked | 55 | 81 | JNI | Null references (4); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/delete/use_case/` | blocked | 52 | 81 | JNI | Null references (3); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/issue/services/` | blocked | 103 | 81 | JNI | Callback-shaped APIs (2); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/services/` | blocked | 105 | 80 | JNI | Callback-shaped APIs (4); Class inheritance (3) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/persistence/adapters/` | blocked | 45 | 80 | JNI | Hash iteration order (1); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/persistence/adapters/` | blocked | 121 | 80 | JNI | Null references (6); Callback-shaped APIs (4) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/create/use_case/` | blocked | 75 | 80 | JNI | Null references (4); Exceptions (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/cancel/use_case/` | blocked | 68 | 80 | JNI | Null references (4); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/pay_purchase/use_case/` | blocked | 48 | 79 | JNI | Callback-shaped APIs (1); Null references (1) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/adapters/` | blocked | 180 | 79 | JNI | Callback-shaped APIs (14); Class inheritance (2) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/register/use_case/` | blocked | 113 | 79 | JNI | Callback-shaped APIs (3); Null references (3) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/suppliers/application/update/use_case/` | blocked | 87 | 79 | JNI | Null references (5); Callback-shaped APIs (4) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/web/` | blocked | 93 | 79 | JNI | Hash iteration order (1); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/services/` | blocked | 32 | 79 | JNI | Class inheritance (1); Callback-shaped APIs (1) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_invoice/use_case/` | blocked | 82 | 79 | JNI | Callback-shaped APIs (4); Null references (3) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/create/use_case/` | ready | 139 | 79 | JNI | Callback-shaped APIs (6); Null references (6) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/exit/use_case/` | blocked | 91 | 78 | JNI | Null references (6); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/persistence/adapters/` | blocked | 85 | 78 | JNI | Hash iteration order (1); Callback-shaped APIs (5) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/email/use_case/` | blocked | 82 | 78 | JNI | Null references (3); Callback-shaped APIs (2) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/update/use_case/` | blocked | 82 | 77 | JNI | Callback-shaped APIs (5); Null references (3) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/update/use_case/` | blocked | 111 | 76 | JNI | Null references (6); Callback-shaped APIs (4) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/application/confirm/use_case/` | ready | 157 | 76 | JNI | Hash iteration order (2); Null references (12) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/excel/` | ready | 218 | 75 | JNI | Dynamic typing (6); Null references (4) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/queries/` | blocked | 45 | 74 | JNI | Hash iteration order (3); Dynamic typing (2) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/duplicate/use_case/` | blocked | 96 | 74 | JNI | Callback-shaped APIs (6); Null references (5) |
| 4 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/persistence/adapters/` | blocked | 121 | 73 | JNI | Hash iteration order (3); Callback-shaped APIs (5) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/company/application/services/` | blocked | 158 | 73 | JNI | Null references (19) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_order/use_case/` | blocked | 85 | 73 | JNI | Null references (9); Callback-shaped APIs (4) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/audit/application/record/use_case/` | blocked | 84 | 70 | JNI | Null references (6); Callback-shaped APIs (3) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/persistence/adapters/` | blocked | 132 | 70 | JNI | Hash iteration order (3); Null references (10) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/messaging/` | blocked | 132 | 70 | JNI | String offsets and slicing (2); Null references (5) |
| 4 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/application/create/use_case/` | ready | 136 | 70 | JNI | Hash iteration order (3); Callback-shaped APIs (6) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/transfer/use_case/` | blocked | 116 | 69 | JNI | Hash iteration order (2); Null references (6) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/application/photos/use_case/` | blocked | 108 | 68 | JNI | Hash iteration order (2); Callback-shaped APIs (11) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/pay_customer_debt/use_case/` | ready | 206 | 68 | JNI | Hash iteration order (3); Callback-shaped APIs (8) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/pay_partial_debt/use_case/` | ready | 206 | 68 | JNI | Hash iteration order (3); Callback-shaped APIs (8) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/web/` | blocked | 126 | 68 | JNI | Hash iteration order (1); Dynamic typing (6) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/entry/use_case/` | blocked | 136 | 67 | JNI | Hash iteration order (2); Null references (14) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/get/use_case/` | blocked | 111 | 67 | JNI | Hash iteration order (3); Callback-shaped APIs (14) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/update/use_case/` | blocked | 119 | 67 | JNI | Hash iteration order (3); Callback-shaped APIs (7) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/persistence/adapters/` | blocked | 130 | 66 | JNI | Null references (17); Callback-shaped APIs (4) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/application/services/` | blocked | 121 | 64 | JNI | Callback-shaped APIs (11); Null references (5) |
| 4 | `src/main/java/com/parsun/parsun_api/portal/application/services/` | blocked | 119 | 62 | JNI | Hash iteration order (3); Callback-shaped APIs (11) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/list/use_case/` | blocked | 171 | 62 | JNI | Hash iteration order (2); Null references (17) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/application/create/use_case/` | blocked | 162 | 60 | JNI | Hash iteration order (4); Null references (11) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/application/update/use_case/` | blocked | 149 | 60 | JNI | Hash iteration order (4); Callback-shaped APIs (12) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/adapters/` | blocked | 197 | 60 | JNI | Hash iteration order (7); Null references (7) |
| 4 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/integration/` | blocked | 190 | 58 | JNI | Hash iteration order (3); Callback-shaped APIs (8) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/infrastructure/persistence/adapters/` | blocked | 217 | 58 | JNI | Hash iteration order (4); Callback-shaped APIs (12) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/auth/mfa/infrastructure/services/` | blocked | 160 | 54 | JNI | String offsets and slicing (3); Integer width and overflow (8) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/adapters/` | blocked | 227 | 51 | JNI | Hash iteration order (2); Null references (25) |
| 4 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/integration/` | blocked | 345 | 50 | JNI | Hash iteration order (9); Class inheritance (11) |
| 4 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/queries/` | blocked | 160 | 50 | JNI | Hash iteration order (3); Dynamic typing (10) |
| 4 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/integration/` | blocked | 509 | 48 | JNI | Hash iteration order (3); Callback-shaped APIs (29) |
| 4 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/queries/` | blocked | 551 | 30 | JNI | Hash iteration order (7); Callback-shaped APIs (20) |
| 4 | `src/main/java/com/parsun/parsun_api/infrastructure/config/` | blocked | 1504 | 0 | JNI | Hash iteration order (10); Regex features the `regex` crate lacks (6) |
| 4 | `src/main/java/com/parsun/parsun_api/infrastructure/seed/steps/` | blocked | 3273 | 0 | JNI | Hash iteration order (27); Null references (112) |
| 4 | `src/main/java/com/parsun/parsun_api/infrastructure/seed/valery/` | blocked | 1572 | 0 | JNI | Hash iteration order (14); String offsets and slicing (7) |
| 5 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/config/` | blocked | 47 | 97 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/config/` | blocked | 30 | 97 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/config/` | blocked | 74 | 92 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/config/` | blocked | 61 | 92 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/config/` | blocked | 140 | 91 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/web/` | blocked | 51 | 91 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/platform/audit/application/get_events/use_case/` | ready | 43 | 91 | JNI | Callback-shaped APIs (3); Class inheritance (1) |
| 5 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/config/` | blocked | 140 | 91 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/web/` | blocked | 87 | 90 | JNI | Null references (1) |
| 5 | `src/main/java/com/parsun/parsun_api/shared/infrastructure/security/` | blocked | 15 | 90 | JNI | Class inheritance (1) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/web/` | blocked | 35 | 87 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/web/` | blocked | 42 | 87 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/config/` | blocked | 59 | 87 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/config/` | blocked | 88 | 86 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/config/` | blocked | 80 | 86 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/infrastructure/config/` | blocked | 136 | 85 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/infrastructure/config/` | blocked | 125 | 85 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/confirm/use_case/` | blocked | 64 | 85 | JNI | Null references (3); Callback-shaped APIs (1) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/config/` | blocked | 125 | 85 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/web/` | blocked | 80 | 84 | JNI | Null references (1) |
| 5 | `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/web/` | blocked | 78 | 84 | JNI | Null references (1) |
| 5 | `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/web/` | blocked | 95 | 84 | JNI | Null references (1) |
| 5 | `src/main/java/com/parsun/parsun_api/partners/customers/infrastructure/config/` | blocked | 155 | 84 | JNI | - |
| 5 | `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/web/` | blocked | 90 | 84 | JNI | Null references (1) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/web/` | blocked | 75 | 84 | JNI | Dynamic typing (1) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/web/` | blocked | 75 | 84 | JNI | Dynamic typing (1) |
| 5 | `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/web/` | blocked | 70 | 83 | JNI | Dynamic typing (2) |
| 5 | `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/web/` | blocked | 75 | 83 | JNI | Dynamic typing (2) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/config/` | blocked | 159 | 82 | JNI | Callback-shaped APIs (14) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/auth/user/application/update/use_case/` | blocked | 114 | 82 | JNI | Null references (8); Callback-shaped APIs (2) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/delete/use_case/` | ready | 111 | 82 | JNI | Callback-shaped APIs (9); Null references (9) |
| 5 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/web/` | blocked | 202 | 80 | JNI | Dynamic typing (2) |
| 5 | `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/web/` | blocked | 120 | 80 | JNI | Null references (5) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/web/` | blocked | 139 | 78 | JNI | Dynamic typing (2); Null references (2) |
| 5 | `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/web/` | blocked | 170 | 77 | JNI | Null references (6); Exceptions (2) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/queries/services/` | blocked | 150 | 77 | JNI | Callback-shaped APIs (6); Class inheritance (4) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/auth/authorization/infrastructure/web/` | blocked | 90 | 76 | JNI | Hash iteration order (1); Class inheritance (2) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/web/` | blocked | 156 | 75 | JNI | Dynamic typing (3); Null references (2) |
| 5 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/web/` | blocked | 275 | 72 | JNI | Null references (9); Exceptions (12) |
| 5 | `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/web/` | blocked | 193 | 70 | JNI | Null references (13); Callback-shaped APIs (2) |
| 5 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/web/` | blocked | 191 | 69 | JNI | Dynamic typing (6); Division and modulo (2) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/config/` | blocked | 126 | 69 | JNI | String offsets and slicing (1); Null references (6) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/integration/` | blocked | 130 | 69 | JNI | Null references (6); Callback-shaped APIs (5) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/create/from_quote/services/` | blocked | 79 | 69 | JNI | Null references (7); Callback-shaped APIs (3) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/auth/department/application/use_case/` | blocked | 134 | 68 | JNI | Null references (9); Callback-shaped APIs (5) |
| 5 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/excel/` | ready | 475 | 66 | JNI | Dynamic typing (12); Null references (10) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/excel/` | ready | 390 | 65 | JNI | Null references (11); Dynamic typing (8) |
| 5 | `src/main/java/com/parsun/parsun_api/platform/auth/role/application/use_case/` | blocked | 180 | 64 | JNI | Callback-shaped APIs (11); Null references (11) |
| 5 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/create/use_case/` | blocked | 235 | 62 | JNI | Null references (11); Callback-shaped APIs (9) |
| 5 | `src/main/java/com/parsun/parsun_api/shared/infrastructure/pdf/` | blocked | 380 | 29 | JNI | String offsets and slicing (3); Null references (13) |
| 5 | `src/main/java/com/parsun/parsun_api/portal/application/operations/use_case/` | blocked | 1396 | 4 | JNI | Hash iteration order (7); Regexes built at runtime (2) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/create/from_order/services/` | ready | 20 | 100 | JNI | Null references (4); Class inheritance (1) |
| 6 | `src/main/java/com/parsun/parsun_api/platform/auth/department/infrastructure/web/` | blocked | 51 | 89 | JNI | Null references (1) |
| 6 | `src/main/java/com/parsun/parsun_api/platform/auth/role/infrastructure/web/` | blocked | 50 | 89 | JNI | Null references (1) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/config/` | blocked | 53 | 87 | JNI | - |
| 6 | `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/config/` | blocked | 49 | 86 | JNI | Clock and random numbers (1) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/config/` | blocked | 141 | 84 | JNI | - |
| 6 | `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/web/` | blocked | 80 | 83 | JNI | Dynamic typing (2) |
| 6 | `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/web/` | blocked | 113 | 82 | JNI | Dynamic typing (2) |
| 6 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/pdf/` | ready | 191 | 81 | JNI | Null references (6); Class inheritance (2) |
| 6 | `src/main/java/com/parsun/parsun_api/portal/infrastructure/config/` | blocked | 305 | 80 | JNI | - |
| 6 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/pdf/` | ready | 239 | 78 | JNI | Null references (9); Class inheritance (3) |
| 6 | `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/web/` | blocked | 217 | 76 | JNI | Null references (4); Callback-shaped APIs (1) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/web/` | blocked | 159 | 74 | JNI | Null references (8); Dynamic typing (2) |
| 6 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/pdf/` | ready | 295 | 70 | JNI | Null references (7); Class inheritance (3) |
| 6 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/infrastructure/pdf/` | blocked | 98 | 59 | JNI | Regexes built at runtime (2); Null references (10) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/pdf/` | ready | 433 | 59 | JNI | Null references (13); Callback-shaped APIs (4) |
| 6 | `src/main/java/com/parsun/parsun_api/portal/infrastructure/web/` | blocked | 682 | 57 | JNI | Null references (9); Callback-shaped APIs (4) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/pdf/` | ready | 414 | 57 | JNI | Null references (12); Callback-shaped APIs (4) |
| 6 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/pdf/` | ready | 279 | 51 | JNI | String offsets and slicing (3); Regex features the `regex` crate lacks (1) |
| 6 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/pdf/` | caution | 800 | 27 | JNI | String offsets and slicing (3); Null references (18) |
| 6 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/pdf/` | caution | 873 | 24 | JNI | String offsets and slicing (3); Null references (27) |
| 7 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/config/` | blocked | 91 | 92 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/config/` | blocked | 33 | 87 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/infrastructure/config/` | blocked | 21 | 87 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/config/` | blocked | 36 | 87 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/config/` | blocked | 38 | 87 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/config/` | blocked | 36 | 87 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/config/` | blocked | 35 | 87 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/config/` | blocked | 73 | 86 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/config/` | blocked | 120 | 85 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/config/` | blocked | 147 | 84 | JNI | - |
| 7 | `src/main/java/com/parsun/parsun_api/platform/company/infrastructure/services/` | blocked | 65 | 74 | JNI | Null references (5); Class inheritance (1) |
| 8 | `src/main/java/com/parsun/parsun_api/platform/company/infrastructure/web/` | blocked | 112 | 79 | JNI | Null references (4); Exceptions (3) |

## Maven dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `org.springframework` | 348 | axum | none | a framework is an application rewrite, not a port |
| `com.parsun` | 246 | ? | unknown |  |
| `jakarta.validation` | 87 | ? | unknown |  |
| `jakarta.persistence` | 47 | ? | unknown |  |
| `jakarta.transaction` | 43 | ? | unknown |  |
| `org.hibernate` | 27 | ? | unknown |  |
| `com.itextpdf` | 10 | ? | unknown |  |
| `jakarta.servlet` | 6 | ? | unknown |  |
| `org.apache` | 3 | ? | unknown |  |
| `io.jsonwebtoken` | 1 | ? | unknown |  |
| `io.swagger` | 1 | ? | unknown |  |
| `org.aspectj` | 1 | ? | unknown |  |
| `software.amazon` | 1 | ? | unknown |  |
| `lombok` | 25 | derive macros | good | Lombok's generated code becomes derives |
| `org.slf4j` | 10 | tracing | good |  |
| `com.fasterxml.jackson` | 6 | serde_json | good |  |

## Blocked

- `src/main/java/com/parsun/parsun_api/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/analytics/dashboard/application/summary/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/analytics/dashboard/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/analytics/dashboard/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/application/queries/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/categories/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/price_types/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/application/photos/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/application/queries/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/application/transactions/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/catalog/products/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/customer_debt/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/payment_history/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/summary/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/application/supplier_purchases/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/application/generate_accounts_payable_pdf/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/infrastructure/pdf/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payables/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/queries/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/queries/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/toggle/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payment_methods/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/collection/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/credit/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/approve/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/balance/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/pay_purchase/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/pay_supplier_debt/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/reject/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/payable/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/payments/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/customer_debt/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/customer_invoices/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/payment_history/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/application/summary/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/finance/treasury/receivables/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/infrastructure/seed/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/infrastructure/seed/steps/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/infrastructure/seed/valery/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/management/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/adjustment/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/deduction/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/entry/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/exit/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/invoices/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/minimum/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/movements/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/providerreturns/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/purchases/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/queries/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/returns/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/application/transfer/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/inventory/warehouses/stock/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/add/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/advance/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/consume/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/refund/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/balance/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/credit/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/credit/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/credit/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/credit/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/list/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/portal/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/queries/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/register/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/profile/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/grant/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/application/revoke/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/customers/warehouse_access/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/application/queries/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/application/register/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/partners/suppliers/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/application/record/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/aspect/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/audit/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/login/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authentication/application/mappers/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/security/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authentication/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authorization/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authorization/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authorization/infrastructure/security/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/authorization/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/department/application/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/department/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/mfa/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/mfa/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/mfa/infrastructure/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/mfa/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/preferences/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/role/application/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/role/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/token/application/logout/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/token/application/refresh/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/token/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/email/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/mappers/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/password/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/queries/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/register/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/infrastructure/mail/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/auth/user/verification/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/infrastructure/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/settings/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/settings/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/settings/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/units/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/units/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/company/units/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/messaging/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/platform/notifications/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/portal/application/dto/request/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/portal/application/operations/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/portal/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/portal/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/portal/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/application/products/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/procurement/purchases/returns/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/list/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/application/queries/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/credit_notes/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/list/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/application/queries/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/debit_notes/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/cancel/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/confirm/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/create/from_quote/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/create/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/delete/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/duplicate/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/get/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/issue/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/issue/validation/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/list/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/queries/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/invoices/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/mappers/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/queries/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/application/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/invoices/returns/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/application/create/from_quote/services/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/orders/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_invoice/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/application/convert_to_order/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/application/products/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/application/update/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/application/warehouses/use_case/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/persistence/adapters/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/persistence/repositories/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/integration/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/sales/quotes/reporting/infrastructure/web/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/infrastructure/i18n/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/infrastructure/pagination/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/infrastructure/pdf/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/infrastructure/persistence/queries/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/infrastructure/security/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/config/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/images/`: `org.springframework` has no Rust equivalent.
- `src/main/java/com/parsun/parsun_api/shared/storage/infrastructure/web/`: `org.springframework` has no Rust equivalent.

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Regexes built at runtime** (High): Patterns come from data or config, in the original language's regex syntax. Rust regex syntax differs, so user-visible behavior can change. Pin it with tests on real patterns.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Java integer `/` and `%` truncate toward zero and the remainder takes the sign of the dividend, like Rust: do not add a floor correction or switch to `div_euclid`, each changes some results when an operand is negative. An integer zero divisor throws ArithmeticException: return `Err`, since `wrapping_div` panics on it too. `MIN_VALUE / -1` wraps to `MIN_VALUE` and `MIN_VALUE % -1` is 0, where Rust panics: use `wrapping_div` and `wrapping_rem` at the source's width (`i32` for an int, short or byte, since Java and Kotlin divide those as int, and `i64` for a long). Float division by zero gives an infinity or NaN, as in Rust.
- **Hash iteration order** (High): Set and map iteration order comes from the source language's hash function. A port cannot reproduce it: sort before output, or make the order part of the contract.
- **Null references** (Medium): Any reference may be null in the source: decide per parameter whether it is `Option` and what null means, instead of mapping every value to `Option`.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a recording cannot pin them down, and `record` cannot fix the clock or the seed of a Java original. `bridge` keeps a function that takes nothing and reads the clock or randomness in Java, since its one recorded case is one moment. For the others, pass the time and the seed in as parameters, so the same arguments give the same result in the original and in the port.
- **State outside the arguments (globals, environment)** (Medium): A function that reads or changes a module, package or global variable, or reads the environment, does not depend on its arguments alone: a port owns a second copy of the variable (other code of the source module no longer sees its changes) and a recording holds this machine's value. `bridge` keeps such an export in the source language; port it together with the state, or pass the state in as a parameter.
- **Global and app state** (Medium): The result depends on state the running app owns: a singleton reached through a static accessor (`LocaleManager.instance()`, `getInstance()`) or a static field that changes. A port has no such state to read, so `bridge` keeps a function that reads it, directly or through the unit's other functions, in the original. Port the pure part with that state as parameters (the locale, the visitor id) and leave the read in the caller.
