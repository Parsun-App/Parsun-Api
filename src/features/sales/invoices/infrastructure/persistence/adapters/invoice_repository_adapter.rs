use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::sales::invoices::domain::{
    entity::{
        credit_note::CreditNote,
        debit_note::DebitNote,
        invoice::{Invoice, InvoiceListFilters, InvoiceListProjection},
        invoice_line::{InvoiceLine, InvoiceWarehouseStock},
        invoice_line_allocation::InvoiceLineAllocation,
        r#return::Return,
        return_line::ReturnLine,
        return_line_allocation::ReturnLineAllocation,
    },
    exceptions::InvoiceError,
    repository::invoice_repository::InvoiceRepository,
};

#[derive(Debug, db::FromRow)]
struct InvoiceRow {
    id: Uuid,
    invoice_number: String,
    order_id: Option<Uuid>,
    order_number: Option<String>,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Uuid,
    created_by_name: String,
    status: String,
    payment_type: Option<String>,
    notes: Option<String>,
    subtotal: f64,
    returned_total: f64,
    return_status: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    issue_date: String,
    due_date: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct InvoiceLineRow {
    id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    quantity: f64,
    returned_quantity: f64,
    unit_price: f64,
    line_total: f64,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    base_quantity: f64,
}

#[derive(Debug, db::FromRow)]
struct AllocationRow {
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_code: Option<String>,
    warehouse_name: Option<String>,
    allocated: f64,
    available: f64,
}

#[derive(Debug, db::FromRow)]
struct StockRow {
    warehouse_id: Uuid,
    warehouse_code: String,
    warehouse_name: String,
    quantity: f64,
    reserved: f64,
    available: f64,
}

#[derive(Debug, db::FromRow)]
struct NoteRow {
    id: Uuid,
    note_number: String,
    customer_id: Uuid,
    invoice_id: Uuid,
    amount: f64,
    reason: String,
    created_by: Uuid,
    created_by_name: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnHeaderRow {
    id: Uuid,
    return_number: String,
    invoice_id: Uuid,
    customer_id: Uuid,
    return_type: String,
    reason: String,
    total: f64,
    created_by: Uuid,
    created_by_name: String,
    status: String,
    cancelled_reason: Option<String>,
    cancelled_at: Option<String>,
    cancelled_by: Option<Uuid>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnLineRow {
    id: Uuid,
    invoice_line_id: Uuid,
    product_id: Uuid,
    quantity: f64,
    unit_price: f64,
    subtotal: f64,
}

#[derive(Debug, db::FromRow)]
struct ReturnAllocationRow {
    return_line_id: Uuid,
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    allocated: f64,
}

#[derive(Debug, db::FromRow)]
struct ListRow {
    id: Uuid,
    invoice_number: String,
    customer_id: Uuid,
    customer_name: String,
    status: String,
    payment_type: Option<String>,
    subtotal: f64,
    returned_total: f64,
    return_status: Option<String>,
    order_id: Option<Uuid>,
    order_number: Option<String>,
    created_at: String,
    issue_date: String,
    due_date: String,
    line_count: i64,
    paid_amount: f64,
    credit_applied: f64,
    debit_applied: f64,
    overdue: bool,
    total_count: i64,
}

#[derive(Clone, Default)]
pub struct InvoiceRepositoryAdapter;

impl InvoiceRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl InvoiceRepository for InvoiceRepositoryAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Invoice>, InvoiceError> {
        let row: Option<InvoiceRow> = db::query!(
            "SELECT i.id, i.invoice_number, i.order_id, i.order_number, i.customer_id,
                    i.customer_name, i.customer_rif, i.created_by, i.created_by_name, i.status,
                    i.payment_type, i.notes, i.subtotal::float8 AS subtotal,
                    i.returned_total::float8 AS returned_total, i.return_status,
                    to_char(i.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                    i.cancelled_reason,
                    to_char(i.issue_date, 'YYYY-MM-DD') AS issue_date,
                    to_char(i.due_date, 'YYYY-MM-DD') AS due_date,
                    to_char(i.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(i.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM invoices i WHERE i.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };

        let order_ids: Vec<Uuid> =
            db::query!("SELECT order_id FROM invoice_order_links WHERE invoice_id = {id} ORDER BY order_id")
                .select_as()
                .await?;
        let quote_ids: Vec<Uuid> =
            db::query!("SELECT quote_id FROM invoice_quote_links WHERE invoice_id = {id} ORDER BY quote_id")
                .select_as()
                .await?;

        let line_rows: Vec<InvoiceLineRow> = db::query!(
            "SELECT il.id, il.product_id, il.product_name, il.product_code,
                    il.quantity::float8 AS quantity,
                    il.returned_quantity::float8 AS returned_quantity,
                    il.unit_price::float8 AS unit_price,
                    il.line_total::float8 AS line_total,
                    il.sell_by_lot, il.lot_type, il.units_per_lot,
                    il.base_quantity::float8 AS base_quantity
             FROM invoice_lines il
             WHERE il.invoice_id = {id}
             ORDER BY il.product_code, il.id"
        )
        .select_as()
        .await?;

        let mut lines = Vec::with_capacity(line_rows.len());
        for line_row in line_rows {
            let line_id = line_row.id;
            let product_id = line_row.product_id;
            let allocation_rows: Vec<AllocationRow> = db::query!(
                "SELECT a.id, a.warehouse_id, w.code AS warehouse_code, w.name AS warehouse_name,
                        a.allocated::float8 AS allocated,
                        COALESCE((SELECT (ws.quantity - ws.reserved)::float8
                                  FROM warehouse_stock ws
                                  WHERE ws.warehouse_id = a.warehouse_id AND ws.product_id = {product_id}
                                  LIMIT 1), 0)::float8 AS available
                 FROM invoice_line_allocations a
                 LEFT JOIN warehouses w ON w.id = a.warehouse_id
                 WHERE a.invoice_line_id = {line_id}
                 ORDER BY a.id"
            )
            .select_as()
            .await?;
            let allocations = allocation_rows
                .into_iter()
                .map(|allocation| {
                    InvoiceLineAllocation::reconstitute(
                        allocation.id,
                        allocation.warehouse_id,
                        allocation.warehouse_code,
                        allocation.warehouse_name,
                        allocation.allocated,
                        allocation.available,
                    )
                })
                .collect();
            let mut line = InvoiceLine::reconstitute(
                line_row.id,
                line_row.product_id,
                line_row.product_name,
                line_row.product_code,
                line_row.quantity,
                line_row.returned_quantity,
                line_row.unit_price,
                line_row.line_total,
                line_row.sell_by_lot,
                line_row.lot_type,
                line_row.units_per_lot,
                line_row.base_quantity,
                allocations,
            );
            let stocks: Vec<StockRow> = db::query!(
                "SELECT w.id AS warehouse_id, w.code AS warehouse_code, w.name AS warehouse_name,
                        ws.quantity::float8 AS quantity, ws.reserved::float8 AS reserved,
                        (ws.quantity - ws.reserved)::float8 AS available
                 FROM warehouse_stock ws
                 JOIN warehouses w ON w.id = ws.warehouse_id
                 WHERE ws.product_id = {product_id}
                 ORDER BY w.name"
            )
            .select_as()
            .await?;
            line.set_warehouse_stocks(
                stocks
                    .into_iter()
                    .map(|stock| InvoiceWarehouseStock {
                        warehouse_id: stock.warehouse_id,
                        warehouse_code: stock.warehouse_code,
                        warehouse_name: stock.warehouse_name,
                        quantity: stock.quantity,
                        reserved: stock.reserved,
                        available: stock.available,
                    })
                    .collect(),
            );
            lines.push(line);
        }

        let credit_rows: Vec<NoteRow> = db::query!(
            "SELECT cn.id, cn.note_number, cn.customer_id, cn.invoice_id,
                    cn.amount::float8 AS amount, cn.reason, cn.created_by, cn.created_by_name,
                    to_char(cn.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(cn.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM credit_notes cn WHERE cn.invoice_id = {id} ORDER BY cn.created_at, cn.id"
        )
        .select_as()
        .await?;
        let credit_notes = credit_rows
            .into_iter()
            .map(|note| {
                CreditNote::reconstitute(
                    note.id,
                    note.note_number,
                    note.customer_id,
                    note.invoice_id,
                    note.amount,
                    note.reason,
                    note.created_by,
                    note.created_by_name,
                    note.created_at,
                    note.updated_at,
                )
            })
            .collect();

        let debit_rows: Vec<NoteRow> = db::query!(
            "SELECT dn.id, dn.note_number, dn.customer_id, dn.invoice_id,
                    dn.amount::float8 AS amount, dn.reason, dn.created_by, dn.created_by_name,
                    to_char(dn.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(dn.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM debit_notes dn WHERE dn.invoice_id = {id} ORDER BY dn.created_at, dn.id"
        )
        .select_as()
        .await?;
        let debit_notes = debit_rows
            .into_iter()
            .map(|note| {
                DebitNote::reconstitute(
                    note.id,
                    note.note_number,
                    note.customer_id,
                    note.invoice_id,
                    note.amount,
                    note.reason,
                    note.created_by,
                    note.created_by_name,
                    note.created_at,
                    note.updated_at,
                )
            })
            .collect();

        let return_rows: Vec<ReturnHeaderRow> = db::query!(
            "SELECT r.id, r.return_number, r.invoice_id, r.customer_id, r.return_type, r.reason,
                    r.total::float8 AS total, r.created_by, r.created_by_name,
                    r.status, r.cancelled_reason,
                    to_char(r.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                    r.cancelled_by,
                    to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(r.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM returns r WHERE r.invoice_id = {id} AND r.status <> 'CANCELLED' ORDER BY r.created_at, r.id"
        )
        .select_as()
        .await?;
        let mut returns = Vec::with_capacity(return_rows.len());
        for return_row in return_rows {
            let return_id = return_row.id;
            let line_rows: Vec<ReturnLineRow> = db::query!(
                "SELECT rl.id, rl.invoice_line_id, rl.product_id,
                        rl.quantity::float8 AS quantity, rl.unit_price::float8 AS unit_price,
                        rl.line_total::float8 AS subtotal
                 FROM return_lines rl WHERE rl.return_id = {return_id} ORDER BY rl.id"
            )
            .select_as()
            .await?;
            let allocation_rows: Vec<ReturnAllocationRow> = db::query!(
                "SELECT a.return_line_id, a.id, a.warehouse_id,
                        COALESCE(w.name, '') AS warehouse_name, a.allocated::float8 AS allocated
                 FROM return_line_allocations a
                 JOIN return_lines rl ON rl.id = a.return_line_id
                 LEFT JOIN warehouses w ON w.id = a.warehouse_id
                 WHERE rl.return_id = {return_id}
                 ORDER BY a.id"
            )
            .select_as()
            .await?;
            let return_lines = line_rows
                .into_iter()
                .map(|line| {
                    let allocations = allocation_rows
                        .iter()
                        .filter(|allocation| allocation.return_line_id == line.id)
                        .map(|allocation| {
                            ReturnLineAllocation::reconstitute(
                                allocation.id,
                                allocation.warehouse_id,
                                allocation.warehouse_name.clone(),
                                allocation.allocated,
                            )
                        })
                        .collect();
                    ReturnLine::create(
                        line.invoice_line_id,
                        line.product_id,
                        line.quantity,
                        line.unit_price,
                        line.subtotal,
                        allocations,
                    )
                })
                .collect();
            returns.push(Return::reconstitute(
                return_row.id,
                return_row.return_number,
                return_row.invoice_id,
                return_row.customer_id,
                return_row.return_type,
                return_row.reason,
                return_row.total,
                return_row.created_by,
                return_row.created_by_name,
                return_lines,
                return_row.created_at,
                return_row.updated_at,
                return_row.status,
                return_row.cancelled_reason,
                return_row.cancelled_at,
                return_row.cancelled_by,
            ));
        }

        Ok(Some(
            Invoice::reconstitute(
                row.id,
                row.invoice_number,
                row.order_id,
                row.order_number,
                order_ids,
                quote_ids,
                row.customer_id,
                row.customer_name,
                row.customer_rif,
                row.created_by,
                row.created_by_name,
                row.status,
                row.payment_type.unwrap_or_default(),
                row.notes,
                row.subtotal,
                row.returned_total,
                row.return_status,
                row.cancelled_at,
                row.cancelled_reason,
                row.issue_date,
                row.due_date,
                lines,
                row.created_at,
                row.updated_at,
            )
            .with_children(credit_notes, debit_notes, returns),
        ))
    }

    async fn save(&self, invoice: &Invoice) -> Result<Invoice, InvoiceError> {
        let id = invoice.id();
        let invoice_number = invoice.invoice_number().to_owned();
        let order_id = invoice.order_id();
        let order_number = invoice.order_number().map(str::to_owned);
        let customer_id = invoice.customer_id();
        let customer_name = invoice.customer_name().to_owned();
        let customer_rif = invoice.customer_rif().to_owned();
        let created_by = invoice.created_by();
        let created_by_name = invoice.created_by_name().to_owned();
        let status = invoice.status().to_owned();
        let payment_type = invoice.payment_type().to_owned();
        let notes = invoice.notes().map(str::to_owned);
        let subtotal = invoice.subtotal();
        let returned_total = invoice.returned_total();
        let return_status = invoice.return_status().map(str::to_owned);
        let cancelled_reason = invoice.cancelled_reason().map(str::to_owned);
        let issue_date = invoice.issue_date().to_owned();
        let due_date = invoice.due_date().to_owned();

        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM invoices WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if exists {
            db::query!(
                "UPDATE invoices SET invoice_number = {invoice_number}, order_id = {order_id},
                        order_number = {order_number}, customer_id = {customer_id},
                        customer_name = {customer_name}, customer_rif = {customer_rif},
                        created_by = {created_by}, created_by_name = {created_by_name},
                        status = {status}, payment_type = {payment_type}, notes = {notes},
                        subtotal = {subtotal}::numeric, returned_total = {returned_total}::numeric,
                        return_status = {return_status}, cancelled_reason = {cancelled_reason},
                        cancelled_at = CASE WHEN {status} = 'CANCELLED' THEN COALESCE(cancelled_at, CURRENT_TIMESTAMP) ELSE cancelled_at END,
                        issue_date = {issue_date}::date, due_date = {due_date}::date,
                        updated_at = CURRENT_TIMESTAMP
                 WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO invoices (id, invoice_number, order_id, order_number, customer_id,
                                       customer_name, customer_rif, created_by, created_by_name,
                                       status, payment_type, notes, subtotal, returned_total,
                                       return_status, cancelled_at, cancelled_reason, issue_date,
                                       due_date, created_at, updated_at)
                 VALUES ({id}, {invoice_number}, {order_id}, {order_number}, {customer_id},
                         {customer_name}, {customer_rif}, {created_by}, {created_by_name},
                         {status}, {payment_type}, {notes}, {subtotal}::numeric,
                         {returned_total}::numeric, {return_status},
                         CASE WHEN {status} = 'CANCELLED' THEN CURRENT_TIMESTAMP ELSE NULL END,
                         {cancelled_reason}, {issue_date}::date, {due_date}::date,
                         CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        db::query!("DELETE FROM invoice_order_links WHERE invoice_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM invoice_quote_links WHERE invoice_id = {id}")
            .delete()
            .await?;
        for order_link in invoice.order_ids() {
            let linked_order_id = *order_link;
            db::query!(
                "INSERT INTO invoice_order_links (invoice_id, order_id) VALUES ({id}, {linked_order_id})
                 ON CONFLICT (invoice_id, order_id) DO NOTHING"
            )
            .insert()
            .await?;
        }
        for quote_link in invoice.quote_ids() {
            let linked_quote_id = *quote_link;
            db::query!(
                "INSERT INTO invoice_quote_links (invoice_id, quote_id) VALUES ({id}, {linked_quote_id})
                 ON CONFLICT (invoice_id, quote_id) DO NOTHING"
            )
            .insert()
            .await?;
        }

        let replace_lines = !exists || status == "DRAFT";
        if replace_lines {
            db::query!(
                "DELETE FROM invoice_line_allocations
                 WHERE invoice_line_id IN (SELECT id FROM invoice_lines WHERE invoice_id = {id})"
            )
            .delete()
            .await?;
            db::query!("DELETE FROM invoice_lines WHERE invoice_id = {id}")
                .delete()
                .await?;

            for line in invoice.lines() {
                let line_id = line.id();
                let product_id = line.product_id();
                let product_name = line.product_name().to_owned();
                let product_code = line.product_code().to_owned();
                let quantity = line.quantity();
                let returned_quantity = line.returned_quantity();
                let unit_price = line.unit_price();
                let line_total = line.line_total();
                let sell_by_lot = line.sell_by_lot();
                let lot_type = line.lot_type().map(str::to_owned);
                let units_per_lot = line.units_per_lot();
                let base_quantity = line.base_quantity();
                db::query!(
                    "INSERT INTO invoice_lines (id, invoice_id, product_id, product_name, product_code,
                                                quantity, returned_quantity, unit_price, line_total,
                                                sell_by_lot, lot_type, units_per_lot, base_quantity)
                     VALUES ({line_id}, {id}, {product_id}, {product_name}, {product_code},
                             {quantity}::numeric, {returned_quantity}::numeric, {unit_price}::numeric,
                             {line_total}::numeric, {sell_by_lot}, {lot_type}, {units_per_lot},
                             {base_quantity}::numeric)"
                )
                .insert()
                .await?;
                for allocation in line.allocations() {
                    let allocation_id = allocation.id();
                    let warehouse_id = allocation.warehouse_id();
                    let allocated = allocation.allocated();
                    db::query!(
                        "INSERT INTO invoice_line_allocations (id, invoice_line_id, warehouse_id, allocated)
                         VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocated}::numeric)"
                    )
                    .insert()
                    .await?;
                }
            }
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| InvoiceError::Infrastructure("Unable to save invoice".into()))
    }

    async fn delete_by_id(&self, id: Uuid) -> Result<(), InvoiceError> {
        db::query!(
            "DELETE FROM invoice_line_allocations
             WHERE invoice_line_id IN (SELECT id FROM invoice_lines WHERE invoice_id = {id})"
        )
        .delete()
        .await?;
        db::query!("DELETE FROM invoice_lines WHERE invoice_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM invoice_order_links WHERE invoice_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM invoice_quote_links WHERE invoice_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM invoices WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, InvoiceError> {
        let next: Option<i32> = db::query!(
            "INSERT INTO invoice_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = invoice_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        Ok(next.unwrap_or(1))
    }

    async fn find_page(&self, filters: &InvoiceListFilters) -> Result<(Vec<InvoiceListProjection>, i64), InvoiceError> {
        let search_pattern = filters
            .search
            .as_ref()
            .map(|term| format!("%{}%", term.trim().to_lowercase()));
        let from_date = filters.date_from.clone();
        let to_date = filters.date_to.clone();
        let customer_id = filters.customer_id;
        let statuses = filters.statuses.clone();
        let return_status = filters.return_status.as_ref().map(|value| value.to_lowercase());
        let due_status = filters.due_status.clone();
        let payment_type = filters.payment_type.clone();
        let product_id = filters.product_id;
        let category_id = filters.category_id;

        let where_sql = "
            WHERE ($1::date IS NULL OR i.created_at >= $1::date)
              AND ($2::date IS NULL OR i.created_at < ($2::date + INTERVAL '1 day'))
              AND ($3::uuid IS NULL OR i.customer_id = $3::uuid)
              AND ($4::text IS NULL OR i.status = ANY(string_to_array($4::text, ',')))
              AND ($5::text IS NULL OR i.invoice_number ILIKE $5::text OR i.customer_name ILIKE $5::text OR i.customer_rif ILIKE $5::text)
              AND ($6::text IS NULL OR LOWER(COALESCE(i.return_status, 'NONE')) = ANY(string_to_array($6::text, ',')))
              AND ($7::text IS NULL OR (
                    ($7::text = 'OVERDUE' AND i.due_date < CURRENT_DATE AND i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID'))
                    OR ($7::text = 'CURRENT' AND (i.due_date IS NULL OR i.due_date >= CURRENT_DATE) AND i.status IN ('DRAFT', 'PENDING_PAYMENT', 'PARTIALLY_PAID'))
              ))
              AND ($8::text IS NULL OR LOWER(i.payment_type) = LOWER($8::text))
              AND ($9::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM invoice_lines il WHERE il.invoice_id = i.id AND il.product_id = $9::uuid
              ))
              AND ($10::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM invoice_lines il2
                    JOIN products p ON p.id = il2.product_id
                    WHERE il2.invoice_id = i.id AND p.category_id = $10::uuid
              ))
        ";

        let direction = if filters.order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let column = match filters.order_by.as_str() {
            "invoiceNumber" => "i.invoice_number",
            "customerName" => "i.customer_name",
            "status" => "i.status",
            "subtotal" | "total" => "i.subtotal",
            "paymentType" => "i.payment_type",
            "dueDate" => "i.due_date",
            _ => "i.created_at",
        };
        let order_fragment = format!("{column} {direction}, i.id {direction}");
        let outer_column = column.replacen("i.", "p.", 1);
        let outer_order = format!("{outer_column} {direction}, p.id {direction}");
        let search_order = if filters.search.is_some() {
            "CASE WHEN i.invoice_number ILIKE substring($5::text from 2) OR i.customer_name ILIKE substring($5::text from 2) OR i.customer_rif ILIKE substring($5::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let outer_search_order = if filters.search.is_some() {
            "CASE WHEN p.invoice_number ILIKE substring($5::text from 2) OR p.customer_name ILIKE substring($5::text from 2) OR p.customer_rif ILIKE substring($5::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };

        let connection = db::default_connection()?;
        let offset = filters.page * filters.size;
        let rows_sql = format!(
            "WITH page AS (
                SELECT i.*, COUNT(*) OVER() AS total_count
                FROM invoices i {where_sql}
                ORDER BY {search_order}{order_fragment}
                LIMIT $11 OFFSET $12
             )
             SELECT p.id, p.invoice_number, p.customer_id, p.customer_name, p.status,
                    p.payment_type, p.subtotal::float8 AS subtotal,
                    p.returned_total::float8 AS returned_total, p.return_status,
                    p.order_id, p.order_number,
                    to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(p.issue_date, 'YYYY-MM-DD') AS issue_date,
                    to_char(p.due_date, 'YYYY-MM-DD') AS due_date,
                    COALESCE(il.line_count, 0)::bigint AS line_count,
                    COALESCE(pa.paid_amount, 0)::float8 AS paid_amount,
                    COALESCE(cn.credit_applied, 0)::float8 AS credit_applied,
                    COALESCE(dn.debit_applied, 0)::float8 AS debit_applied,
                    (p.due_date < CURRENT_DATE AND p.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')) AS overdue,
                    p.total_count
             FROM page p
             LEFT JOIN (
                 SELECT il.invoice_id, COUNT(*) AS line_count
                 FROM invoice_lines il
                 WHERE il.invoice_id IN (SELECT id FROM page)
                 GROUP BY il.invoice_id
             ) il ON il.invoice_id = p.id
             LEFT JOIN (
                 SELECT pa.invoice_id, SUM(pa.allocated_amount) AS paid_amount
                 FROM payment_allocations pa
                 JOIN payments pay ON pay.id = pa.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED')
                 WHERE pa.invoice_id IN (SELECT id FROM page)
                 GROUP BY pa.invoice_id
             ) pa ON pa.invoice_id = p.id
             LEFT JOIN (
                 SELECT cn.invoice_id, SUM(cn.amount) AS credit_applied
                 FROM credit_notes cn
                 WHERE cn.invoice_id IN (SELECT id FROM page)
                 GROUP BY cn.invoice_id
             ) cn ON cn.invoice_id = p.id
             LEFT JOIN (
                 SELECT dn.invoice_id, SUM(dn.amount) AS debit_applied
                 FROM debit_notes dn
                 WHERE dn.invoice_id IN (SELECT id FROM page)
                 GROUP BY dn.invoice_id
             ) dn ON dn.invoice_id = p.id
             ORDER BY {outer_search_order}{outer_order}"
        );
        let rows: Vec<ListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(from_date.clone())
            .bind(to_date.clone())
            .bind(customer_id)
            .bind(statuses.clone())
            .bind(search_pattern.clone())
            .bind(return_status.clone())
            .bind(due_status.clone())
            .bind(payment_type.clone())
            .bind(product_id)
            .bind(category_id)
            .bind(filters.size)
            .bind(offset)
            .select_as()
            .await?;
        let total = match rows.first() {
            Some(row) => row.total_count,
            None if offset == 0 => 0,
            None => {
                let count_sql = format!("SELECT COUNT(*) FROM invoices i {where_sql}");
                connection
                    .query(AssertSqlSafe(count_sql))
                    .bind(from_date)
                    .bind(to_date)
                    .bind(customer_id)
                    .bind(statuses)
                    .bind(search_pattern)
                    .bind(return_status)
                    .bind(due_status)
                    .bind(payment_type)
                    .bind(product_id)
                    .bind(category_id)
                    .scalar::<i64>()
                    .await?
                    .unwrap_or(0)
            }
        };
        let content = rows
            .into_iter()
            .map(|row| InvoiceListProjection {
                id: row.id,
                invoice_number: row.invoice_number,
                customer_id: row.customer_id,
                customer_name: row.customer_name,
                status: row.status,
                payment_type: row.payment_type.unwrap_or_default(),
                subtotal: row.subtotal,
                returned_total: row.returned_total,
                return_status: row.return_status,
                order_id: row.order_id,
                order_number: row.order_number,
                created_at: row.created_at,
                issue_date: row.issue_date,
                due_date: row.due_date,
                line_count: row.line_count,
                paid_amount: row.paid_amount,
                credit_applied: row.credit_applied,
                debit_applied: row.debit_applied,
                overdue: row.overdue,
            })
            .collect();
        Ok((content, total))
    }
}
