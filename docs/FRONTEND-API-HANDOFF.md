# Frontend API Handoff — Notes, Returns & Nested Routes

Cambio de paradigma: notas de crédito/débito, devoluciones de factura y devoluciones de compra dejaron de ser recursos de primer nivel y ahora son **hijos del recurso padre** (`/invoices/{invoiceId}/...` y `/purchases/{purchaseId}/...`), igual que `emails`, `phones` y `addresses` dentro de `customers`/`suppliers`.

## ⚠️ Breaking changes

### Rutas eliminadas (ahora responden 404)
- ❌ `GET/POST /api/credit-notes`
- ❌ `GET/DELETE /api/credit-notes/{id}`
- ❌ `GET/POST /api/debit-notes`
- ❌ `GET/DELETE /api/debit-notes/{id}`
- ❌ `GET/POST /api/returns`
- ❌ `GET/DELETE /api/returns/{id}`
- ❌ `GET/POST /api/purchase-returns`
- ❌ `GET/DELETE /api/purchase-returns/{id}`

### Cambios de payload
Los `POST` ya **no llevan** `invoiceId`, `customerId`, `purchaseId` ni `supplierId` en el body; el padre se toma del path y el cliente/proveedor se deriva del padre en backend.

| Recurso | Antes | Ahora |
|---|---|---|
| Notas de crédito | `/api/credit-notes` + `{ customerId, invoiceId, amount, reason }` | `/api/invoices/{invoiceId}/credit-notes` + `{ amount, reason }` |
| Notas de débito | `/api/debit-notes` + `{ customerId, invoiceId, amount, reason }` | `/api/invoices/{invoiceId}/debit-notes` + `{ amount, reason }` |
| Devoluciones factura | `/api/returns` + `{ invoiceId, customerId, returnType, reason, lines }` | `/api/invoices/{invoiceId}/returns` + `{ returnType, reason, lines }` |
| Devoluciones compra | `/api/purchase-returns` + `{ purchaseId, returnType, reason, lines }` | `/api/purchases/{purchaseId}/returns` + `{ returnType, reason, lines }` |

## Autenticación
Todos los endpoints nuevos son `protected` con el mismo JWT Bearer del back-office (`Authorization: Bearer <accessToken>`). Sin token → `401`.

## Endpoints nuevos

### Notas de crédito (hijo de factura)

| Método | Ruta | Respuesta OK |
|---|---|---|
| POST | `/api/invoices/{invoiceId}/credit-notes` | `201 Created` + `CreditNoteResponse` |
| GET | `/api/invoices/{invoiceId}/credit-notes` | `200 OK` + `PageResponse<CreditNoteResponse>` |
| GET | `/api/invoices/{invoiceId}/credit-notes/{id}` | `200 OK` + `CreditNoteResponse` |
| DELETE | `/api/invoices/{invoiceId}/credit-notes/{id}` | `204 No Content` |

**Request body (POST)**
```json
{
  "amount": 5.0,
  "reason": "Ajuste de precio"
}
```

**Response `CreditNoteResponse`**
```json
{
  "id": "uuid",
  "noteNumber": "CN-2026-0001",
  "customerId": "uuid",
  "customerName": "string | null",
  "customerRif": "string | null",
  "invoiceId": "uuid",
  "invoiceNumber": "string | null",
  "amount": 5.0,
  "reason": "Ajuste de precio",
  "createdBy": "uuid",
  "createdByName": "string",
  "createdAt": "YYYY-MM-DDTHH:MM:SS",
  "updatedAt": "YYYY-MM-DDTHH:MM:SS"
}
```

**Query params de listado (camelCase):** `dateFrom`, `dateTo`, `customerId`, `search`, `page`, `size`, `orderBy`, `orderDir`. El filtro por factura lo impone el path.

### Notas de débito (hijo de factura)

Mismo contrato que notas de crédito, cambiando rutas y prefijo de numeración (`DN-...`):

- `POST/GET /api/invoices/{invoiceId}/debit-notes`
- `GET/DELETE /api/invoices/{invoiceId}/debit-notes/{id}`

Request body: `{ "amount": 7.0, "reason": "Cargo adicional" }`.
Response: `DebitNoteResponse` con los mismos campos que `CreditNoteResponse` (cambia `noteNumber` a `DN-...`).
Listado: mismos query params.

### Devoluciones de factura (hijo de factura)

| Método | Ruta | Respuesta OK |
|---|---|---|
| POST | `/api/invoices/{invoiceId}/returns` | `201 Created` + `ReturnResponse` |
| GET | `/api/invoices/{invoiceId}/returns` | `200 OK` + `PageResponse<ReturnListResponse>` |
| GET | `/api/invoices/{invoiceId}/returns/{id}` | `200 OK` + `ReturnResponse` |
| DELETE | `/api/invoices/{invoiceId}/returns/{id}` | `204 No Content` |

**Request body (POST)**
```json
{
  "returnType": "MANUAL",
  "reason": "Producto dañado",
  "lines": [
    {
      "invoiceLineId": "uuid",
      "productId": "uuid",
      "quantity": 1.0,
      "unitPrice": 10.0,
      "subtotal": 10.0,
      "allocations": [
        { "warehouseId": "uuid", "allocated": 1.0 }
      ]
    }
  ]
}
```

Valores válidos de `returnType`: `MANUAL`, `AUTOMATIC` (se normaliza a mayúsculas en backend).

**Response `ReturnResponse`**
```json
{
  "id": "uuid",
  "returnNumber": "RET-2026-0001",
  "invoiceId": "uuid",
  "invoiceNumber": "FAC-2026-0001",
  "customerId": "uuid",
  "customerName": "string",
  "customerRif": "string",
  "returnType": "MANUAL",
  "reason": "Producto dañado",
  "total": 10.0,
  "createdBy": "uuid",
  "createdByName": "string",
  "createdAt": "YYYY-MM-DDTHH:MM:SS",
  "updatedAt": "YYYY-MM-DDTHH:MM:SS",
  "lines": [
    {
      "productId": "uuid",
      "quantity": 1.0,
      "unitPrice": 10.0,
      "subtotal": 10.0,
      "allocations": [
        { "warehouseId": "uuid", "warehouseName": "string", "allocated": 1.0 }
      ]
    }
  ]
}
```

**Response `ReturnListResponse` (items de `content`)**
```json
{
  "id": "uuid",
  "returnNumber": "RET-2026-0001",
  "invoiceId": "uuid",
  "invoiceNumber": "FAC-2026-0001",
  "customerId": "uuid",
  "customerName": "string",
  "returnType": "MANUAL",
  "reason": "Producto dañado",
  "total": 10.0,
  "lineCount": 1,
  "createdAt": "YYYY-MM-DDTHH:MM:SS"
}
```

**Query params de listado:** `dateFrom`, `dateTo`, `customerId`, `search`, `returnType`, `page`, `size`, `orderBy`, `orderDir`.

### Devoluciones de compra (hijo de compra)

| Método | Ruta | Respuesta OK |
|---|---|---|
| POST | `/api/purchases/{purchaseId}/returns` | `201 Created` + `PurchaseReturnResponse` |
| GET | `/api/purchases/{purchaseId}/returns` | `200 OK` + `PageResponse<PurchaseReturnListResponse>` |
| GET | `/api/purchases/{purchaseId}/returns/{id}` | `200 OK` + `PurchaseReturnResponse` |
| DELETE | `/api/purchases/{purchaseId}/returns/{id}` | `204 No Content` |

**Request body (POST)**
```json
{
  "returnType": "MANUAL",
  "reason": "Producto defectuoso",
  "lines": [
    {
      "purchaseLineId": "uuid",
      "productId": "uuid",
      "quantity": 2.0,
      "unitCost": 10.0,
      "subtotal": 20.0,
      "allocations": [
        { "warehouseId": "uuid", "allocated": 2.0 }
      ]
    }
  ]
}
```

**Response `PurchaseReturnResponse`**
```json
{
  "id": "uuid",
  "returnNumber": "PRET-2026-0001",
  "purchaseId": "uuid",
  "purchaseNumber": "COMP-2026-0001",
  "supplierId": "uuid",
  "supplierName": "string",
  "supplierRif": "string",
  "returnType": "MANUAL",
  "reason": "Producto defectuoso",
  "total": 20.0,
  "createdBy": "uuid",
  "createdByName": "string",
  "createdAt": "YYYY-MM-DDTHH:MM:SS",
  "updatedAt": "YYYY-MM-DDTHH:MM:SS",
  "lines": [
    {
      "purchaseLineId": "uuid",
      "productId": "uuid",
      "quantity": 2.0,
      "unitCost": 10.0,
      "subtotal": 20.0,
      "allocations": [
        { "warehouseId": "uuid", "warehouseName": "string", "allocated": 2.0 }
      ]
    }
  ]
}
```

**Response `PurchaseReturnListResponse` (items de `content`)**
```json
{
  "id": "uuid",
  "returnNumber": "PRET-2026-0001",
  "purchaseId": "uuid",
  "purchaseNumber": "COMP-2026-0001",
  "supplierId": "uuid",
  "supplierName": "string",
  "returnType": "MANUAL",
  "reason": "Producto defectuoso",
  "total": 20.0,
  "lineCount": 1,
  "createdAt": "YYYY-MM-DDTHH:MM:SS"
}
```

**Query params de listado:** `dateFrom`, `dateTo`, `supplierId`, `search`, `returnType`, `page`, `size`, `orderBy`, `orderDir`.

## `PageResponse<T>`
```json
{
  "content": [],
  "totalElements": 0,
  "totalPages": 0,
  "size": 10,
  "number": 0,
  "first": true,
  "last": true,
  "empty": true
}
```

## Detalles de padre con hijos anidados

### `GET /api/invoices/{id}`
Sin cambios en campos existentes (incluye `creditApplied`, `debitApplied`, `notesList` con `{ id, noteNumber, type: "CREDIT" | "DEBIT", amount, reason, applicationDate }` y `returns`). Además:
- `returns`: devoluciones de la factura (mismo shape que `ReturnDetail` existente: `id`, `returnNumber`, `returnType`, `reason`, `total`, `createdAt`, `createdByName`, `lines`).
- Para listar/crear/eliminar notas o devoluciones usa los endpoints anidados.

### `GET /api/purchases/{id}`
Ahora incluye `returns` (además de `returnedTotal`, `returnStatus` en el padre):
```json
{
  "id": "uuid",
  "purchaseNumber": "COMP-2026-0001",
  "returnedTotal": 40.0,
  "returns": [
    {
      "id": "uuid",
      "returnNumber": "PRET-2026-0001",
      "returnType": "MANUAL",
      "reason": "Producto defectuoso",
      "total": 40.0,
      "createdBy": "uuid",
      "createdByName": "string",
      "createdAt": "YYYY-MM-DDTHH:MM:SS",
      "lines": [
        {
          "purchaseLineId": "uuid",
          "productId": "uuid",
          "quantity": 4.0,
          "unitCost": 10.0,
          "subtotal": 40.0,
          "allocations": [
            { "warehouseId": "uuid", "allocated": 4.0 }
          ]
        }
      ]
    }
  ]
}
```

## Errores esperados
| Situación | Status |
|---|---|
| Sin token / token inválido | `401` |
| UUID de padre/hijo inválido | `400` |
| Validación (monto <= 0, razón vacía, líneas vacías, etc.) | `400` |
| Factura/compra padre inexistente | `404` |
| Hijo inexistente o que no pertenece al padre del path | `404` |
| Factura `CANCELLED`/`FULLY_RETURNED` o compra no retornable | `409` |
| Ruta antigua global (`/credit-notes`, `/debit-notes`, `/returns`, `/purchase-returns`) | `404` |

## Checklist de migración frontend
1. Reemplazar todas las llamadas a `/api/credit-notes` por `/api/invoices/{invoiceId}/credit-notes` (usar el `invoiceId` del contexto/detalle).
2. Reemplazar `/api/debit-notes` por `/api/invoices/{invoiceId}/debit-notes`.
3. Reemplazar `/api/returns` por `/api/invoices/{invoiceId}/returns`.
4. Reemplazar `/api/purchase-returns` por `/api/purchases/{purchaseId}/returns`.
5. Quitar `invoiceId`, `customerId`, `purchaseId` y `supplierId` de los bodies de creación.
6. Si hay pantallas globales de "todas las notas/devoluciones", pasan a ser listados por factura/compra (o se consultan desde el detalle del padre).
7. En el detalle de factura leer `notesList` y `returns`; en el detalle de compra leer `returns`.
8. Actualizar tests/E2E del frontend con los nuevos paths y bodies.

## Reportes de Cierre de Caja

Endpoints protegidos (JWT Bearer). Filtro opcional `date=YYYY-MM-DD`; si se omite, usa el día actual.

| Método | Ruta | Respuesta OK |
|---|---|---|
| GET | `/api/reports/finance/cash-closing/detail/pdf?date=YYYY-MM-DD` | `200 OK` + `application/pdf` |
| GET | `/api/reports/finance/cash-closing/detail/excel?date=YYYY-MM-DD` | `200 OK` + XLSX |
| GET | `/api/reports/finance/cash-closing/summary/pdf?date=YYYY-MM-DD` | `200 OK` + `application/pdf` |
| GET | `/api/reports/finance/cash-closing/summary/excel?date=YYYY-MM-DD` | `200 OK` + XLSX |

- Tipos de documento en el detalle: `FAC` (factura), `DEV` (devolución), `ANT` (anticipo recibido), `PAG` (pago) y `NC` (nota de crédito).
- Columnas dinámicas por forma de pago (catálogo `payment_methods`) más **Saldo a Favor Aplicado** y **Nota de Crédito Aplicada** como conceptos separados.
- `date` con formato inválido responde `400`.
- Requieren el permiso `FINANCE_TREASURY_CASH_CLOSING_REPORT_PDF` (módulo `FINANCE_TREASURY_CASH_CLOSING`).
