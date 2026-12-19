use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::sales::quotes::domain::{
    entity::{
        quote::{Quote, QuoteListFilters, QuoteListProjection},
        quote_allocation::QuoteAllocation,
        quote_line::{QuoteLine, WarehouseStockInfo},
    },
    exceptions::QuoteError,
    repository::quote_repository::QuoteRepository,
};

#[derive(Debug, db::FromRow)]
struct QuoteRow {
    id: Uuid,
    quote_number: String,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Option<Uuid>,
    created_by_name: Option<String>,
    status: String,
    expiry_date: Option<String>,
    notes: Option<String>,
    subtotal: f64,
    order_id: Option<Uuid>,
    order_number: Option<String>,
    invoice_id: Option<Uuid>,
    invoice_number: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct QuoteLineRow {
    id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    category_id: Option<Uuid>,
    quantity: f64,
    unit_price: f64,
    line_total: f64,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    base_quantity: f64,
}

#[derive(Debug, db::FromRow)]
struct QuoteAllocationRow {
    id: Uuid,
    product_id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    allocated_quantity: f64,
}

#[derive(Debug, db::FromRow)]
struct StockRow {
    warehouse_id: Uuid,
    warehouse_name: String,
    available: f64,
}

#[derive(Debug, db::FromRow)]
struct ListRow {
    id: Uuid,
    quote_number: String,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    status: String,
    expiry_date: Option<String>,
    subtotal: f64,
    created_by: Option<Uuid>,
    created_by_name: Option<String>,
    created_at: String,
    updated_at: String,
    stock_assigned: bool,
}

#[derive(Clone, Default)]
pub struct PostgresQuoteRepositoryAdapter;

impl PostgresQuoteRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl QuoteRepository for PostgresQuoteRepositoryAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Quote>, QuoteError> {
        let row: Option<QuoteRow> = db::query!(
            "SELECT q.id, q.quote_number, q.customer_id, q.customer_name, q.customer_rif,
                    q.created_by, q.created_by_name, q.status,
                    to_char(q.expiry_date, 'YYYY-MM-DD') AS expiry_date,
                    q.notes, q.subtotal::float8 AS subtotal,
                    q.order_id, q.order_number, q.invoice_id, q.invoice_number,
                    to_char(q.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                    q.cancelled_reason,
                    to_char(q.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(q.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM quotes q WHERE q.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };

        let line_rows: Vec<QuoteLineRow> = db::query!(
            "SELECT ql.id, ql.product_id, ql.product_name, ql.product_code,
                    s.category_id,
                    ql.quantity::float8 AS quantity,
                    ql.unit_price::float8 AS unit_price,
                    ql.line_total::float8 AS line_total,
                    ql.sell_by_lot, ql.lot_type, ql.units_per_lot,
                    ql.base_quantity::float8 AS base_quantity
             FROM quote_lines ql
             LEFT JOIN quote_line_category_snapshots s ON s.quote_line_id = ql.id
             WHERE ql.quote_id = {id}
             ORDER BY ql.product_code, ql.id"
        )
        .select_as()
        .await?;

        let mut lines = Vec::with_capacity(line_rows.len());
        for line_row in line_rows {
            let line_id = line_row.id;
            let product_id = line_row.product_id;
            let allocation_rows: Vec<QuoteAllocationRow> = db::query!(
                "SELECT a.id, a.product_id, a.warehouse_id, a.warehouse_name,
                        a.allocated_quantity::float8 AS allocated_quantity
                 FROM quote_allocations a
                 WHERE a.quote_line_id = {line_id}
                 ORDER BY a.id"
            )
            .select_as()
            .await?;
            let allocations = allocation_rows
                .into_iter()
                .map(|allocation| {
                    QuoteAllocation::reconstitute(
                        allocation.id,
                        allocation.product_id,
                        allocation.warehouse_id,
                        allocation.warehouse_name,
                        allocation.allocated_quantity,
                    )
                })
                .collect();
            let mut line = QuoteLine::reconstitute(
                line_row.id,
                line_row.product_id,
                line_row.product_name,
                line_row.product_code,
                line_row.category_id,
                line_row.quantity,
                line_row.unit_price,
                line_row.line_total,
                line_row.sell_by_lot,
                line_row.lot_type,
                line_row.units_per_lot,
                line_row.base_quantity,
                allocations,
            );
            let stocks: Vec<StockRow> = db::query!(
                "SELECT w.id AS warehouse_id, w.name AS warehouse_name,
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
                    .map(|stock| WarehouseStockInfo {
                        warehouse_id: stock.warehouse_id,
                        warehouse_name: stock.warehouse_name,
                        available: stock.available,
                    })
                    .collect(),
            );
            lines.push(line);
        }

        Ok(Some(Quote::reconstitute(
            row.id,
            row.quote_number,
            row.customer_id,
            row.customer_name,
            row.customer_rif,
            row.created_by,
            row.created_by_name,
            row.status,
            row.expiry_date,
            row.notes,
            row.subtotal,
            row.order_id,
            row.order_number,
            row.invoice_id,
            row.invoice_number,
            row.cancelled_at,
            row.cancelled_reason,
            lines,
            row.created_at,
            row.updated_at,
        )))
    }

    async fn save(&self, quote: &Quote) -> Result<Quote, QuoteError> {
        let id = quote.id();
        let quote_number = quote.quote_number().to_owned();
        let customer_id = quote.customer_id();
        let customer_name = quote.customer_name().to_owned();
        let customer_rif = quote.customer_rif().to_owned();
        let created_by = quote.created_by();
        let created_by_name = quote.created_by_name().map(str::to_owned);
        let status = quote.status().to_owned();
        let expiry_date = quote.expiry_date().map(str::to_owned);
        let notes = quote.notes().map(str::to_owned);
        let subtotal = quote.subtotal();
        let order_id = quote.order_id();
        let order_number = quote.order_number().map(str::to_owned);
        let invoice_id = quote.invoice_id();
        let invoice_number = quote.invoice_number().map(str::to_owned);
        let cancelled_reason = quote.cancelled_reason().map(str::to_owned);

        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM quotes WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if exists {
            db::query!(
                "UPDATE quotes SET quote_number = {quote_number}, customer_id = {customer_id},
                        customer_name = {customer_name}, customer_rif = {customer_rif},
                        created_by = {created_by}, created_by_name = {created_by_name},
                        status = {status}, expiry_date = {expiry_date}::date, notes = {notes},
                        subtotal = {subtotal}::numeric, order_id = {order_id},
                        order_number = {order_number}, invoice_id = {invoice_id},
                        invoice_number = {invoice_number}, cancelled_reason = {cancelled_reason},
                        cancelled_at = CASE WHEN {status} = 'CANCELLED' THEN COALESCE(cancelled_at, CURRENT_TIMESTAMP) ELSE cancelled_at END,
                        updated_at = CURRENT_TIMESTAMP
                 WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO quotes (id, quote_number, customer_id, customer_name, customer_rif,
                                     created_by, created_by_name, status, expiry_date, notes,
                                     subtotal, order_id, order_number, invoice_id, invoice_number,
                                     cancelled_at, cancelled_reason, created_at, updated_at)
                 VALUES ({id}, {quote_number}, {customer_id}, {customer_name}, {customer_rif},
                         {created_by}, {created_by_name}, {status}, {expiry_date}::date, {notes},
                         {subtotal}::numeric, {order_id}, {order_number}, {invoice_id}, {invoice_number},
                         CASE WHEN {status} = 'CANCELLED' THEN CURRENT_TIMESTAMP ELSE NULL END,
                         {cancelled_reason}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        db::query!("DELETE FROM quote_allocations WHERE quote_id = {id}")
            .delete()
            .await?;
        db::query!(
            "DELETE FROM quote_line_category_snapshots
             WHERE quote_line_id IN (SELECT id FROM quote_lines WHERE quote_id = {id})"
        )
        .delete()
        .await?;
        db::query!("DELETE FROM quote_lines WHERE quote_id = {id}")
            .delete()
            .await?;

        for line in quote.lines() {
            let line_id = line.id();
            let product_id = line.product_id();
            let product_name = line.product_name().to_owned();
            let product_code = line.product_code().to_owned();
            let quantity = line.quantity();
            let unit_price = line.unit_price();
            let line_total = line.line_total();
            let sell_by_lot = line.sell_by_lot();
            let lot_type = line.lot_type().map(str::to_owned);
            let units_per_lot = line.units_per_lot();
            let base_quantity = line.base_quantity();
            db::query!(
                "INSERT INTO quote_lines (id, quote_id, product_id, product_name, product_code,
                                          quantity, unit_price, line_total, sell_by_lot, lot_type,
                                          units_per_lot, base_quantity)
                 VALUES ({line_id}, {id}, {product_id}, {product_name}, {product_code},
                         {quantity}::numeric, {unit_price}::numeric, {line_total}::numeric,
                         {sell_by_lot}, {lot_type}, {units_per_lot}, {base_quantity}::numeric)"
            )
            .insert()
            .await?;
            if let Some(category_id) = line.category_id() {
                db::query!(
                    "INSERT INTO quote_line_category_snapshots (quote_line_id, category_id)
                     VALUES ({line_id}, {category_id})"
                )
                .insert()
                .await?;
            }
            for allocation in line.allocations() {
                let allocation_id = allocation.id();
                let allocation_product_id = allocation.product_id();
                let warehouse_id = allocation.warehouse_id();
                let warehouse_name = allocation.warehouse_name().to_owned();
                let allocated_quantity = allocation.allocated_quantity();
                db::query!(
                    "INSERT INTO quote_allocations (id, quote_id, quote_line_id, product_id,
                                                    warehouse_id, warehouse_name, allocated_quantity)
                     VALUES ({allocation_id}, {id}, {line_id}, {allocation_product_id},
                             {warehouse_id}, {warehouse_name}, {allocated_quantity}::numeric)"
                )
                .insert()
                .await?;
            }
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| QuoteError::Infrastructure("Unable to save quote".into()))
    }

    async fn delete(&self, id: Uuid) -> Result<(), QuoteError> {
        db::query!("DELETE FROM quote_allocations WHERE quote_id = {id}")
            .delete()
            .await?;
        db::query!(
            "DELETE FROM quote_line_category_snapshots
             WHERE quote_line_id IN (SELECT id FROM quote_lines WHERE quote_id = {id})"
        )
        .delete()
        .await?;
        db::query!("DELETE FROM quote_lines WHERE quote_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM quotes WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, QuoteError> {
        let next: Option<i32> = db::query!(
            "INSERT INTO quote_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = quote_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        Ok(next.unwrap_or(1))
    }

    async fn find_page(&self, filters: &QuoteListFilters) -> Result<(Vec<QuoteListProjection>, i64), QuoteError> {
        let search_pattern = filters
            .search
            .as_ref()
            .map(|term| format!("%{}%", term.trim().to_lowercase()));
        let from_date = filters.date_from.clone();
        let to_date = filters.date_to.clone();
        let customer_id = filters.customer_id;
        let status = filters.status.clone();
        let product_id = filters.product_id;
        let category_id = filters.category_id;

        let mut where_sql = String::from(
            "WHERE ($1::date IS NULL OR q.created_at >= $1::date)
              AND ($2::date IS NULL OR q.created_at < ($2::date + INTERVAL '1 day'))
              AND ($3::uuid IS NULL OR q.customer_id = $3::uuid)
              AND (
                    ($4::text IS NULL AND q.status IN ('DRAFT', 'CUSTOMER_DRAFT'))
                    OR $4::text = 'ALL'
                    OR ($4::text = 'DRAFTS' AND q.status IN ('DRAFT', 'CUSTOMER_DRAFT'))
                    OR $4::text = q.status
                    OR q.status = ANY(string_to_array($4::text, ','))
              )
              AND ($5::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM quote_lines ql WHERE ql.quote_id = q.id AND ql.product_id = $5::uuid
              ))
              AND ($6::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM quote_lines ql
                    LEFT JOIN quote_line_category_snapshots s ON s.quote_line_id = ql.id
                    LEFT JOIN products p ON p.id = ql.product_id
                    WHERE ql.quote_id = q.id
                      AND (s.category_id = $6::uuid OR p.category_id = $6::uuid)
              ))
              AND ($7::text IS NULL OR q.quote_number ILIKE $7::text OR q.customer_name ILIKE $7::text OR q.customer_rif ILIKE $7::text)",
        );
        if filters.eligible_for_deletion_only {
            where_sql.push_str(" AND NOT EXISTS (SELECT 1 FROM invoice_quote_links iql WHERE iql.quote_id = q.id)");
        }
        if filters.require_stock_assigned_customer_draft {
            where_sql.push_str(
                " AND (q.status <> 'CUSTOMER_DRAFT' OR (
                    (SELECT COUNT(*) FROM quote_lines ql WHERE ql.quote_id = q.id) > 0
                    AND NOT EXISTS (
                        SELECT 1 FROM quote_lines ql WHERE ql.quote_id = q.id
                        AND (
                            NOT EXISTS (SELECT 1 FROM quote_allocations a WHERE a.quote_line_id = ql.id)
                            OR COALESCE((SELECT SUM(a.allocated_quantity) FROM quote_allocations a WHERE a.quote_line_id = ql.id), 0) <> ql.quantity
                        )
                    )
                ))",
            );
        }

        let direction = if filters.order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let column = match filters.order_by.as_str() {
            "quoteNumber" => "q.quote_number",
            "customerName" => "q.customer_name",
            "status" => "q.status",
            "subtotal" => "q.subtotal",
            _ => "q.created_at",
        };
        let order_fragment = format!("{column} {direction}, q.id {direction}");
        let search_order = if filters.search.is_some() {
            "CASE WHEN q.quote_number ILIKE substring($7::text from 2) OR q.customer_name ILIKE substring($7::text from 2) OR q.customer_rif ILIKE substring($7::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };

        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM quotes q {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(from_date.clone())
            .bind(to_date.clone())
            .bind(customer_id)
            .bind(status.clone())
            .bind(product_id)
            .bind(category_id)
            .bind(search_pattern.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        let offset = filters.page * filters.size;
        let rows_sql = format!(
            "SELECT q.id, q.quote_number, q.customer_id, q.customer_name, q.customer_rif, q.status,
                    to_char(q.expiry_date, 'YYYY-MM-DD') AS expiry_date,
                    q.subtotal::float8 AS subtotal, q.created_by, q.created_by_name,
                    to_char(q.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(q.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                    ((SELECT COUNT(*) FROM quote_lines ql WHERE ql.quote_id = q.id) > 0
                     AND NOT EXISTS (
                        SELECT 1 FROM quote_lines ql WHERE ql.quote_id = q.id
                        AND (
                            NOT EXISTS (SELECT 1 FROM quote_allocations a WHERE a.quote_line_id = ql.id)
                            OR COALESCE((SELECT SUM(a.allocated_quantity) FROM quote_allocations a WHERE a.quote_line_id = ql.id), 0) <> ql.quantity
                        )
                     )) AS stock_assigned
             FROM quotes q {where_sql} ORDER BY {search_order}{order_fragment} LIMIT $8 OFFSET $9"
        );
        let rows: Vec<ListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(from_date)
            .bind(to_date)
            .bind(customer_id)
            .bind(status)
            .bind(product_id)
            .bind(category_id)
            .bind(search_pattern)
            .bind(filters.size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| QuoteListProjection {
                id: row.id,
                quote_number: row.quote_number,
                customer_id: row.customer_id,
                customer_name: row.customer_name,
                customer_rif: row.customer_rif,
                status: row.status,
                expiry_date: row.expiry_date,
                subtotal: row.subtotal,
                created_by: row.created_by,
                created_by_name: row.created_by_name,
                created_at: row.created_at,
                updated_at: row.updated_at,
                stock_assigned: row.stock_assigned,
            })
            .collect();
        Ok((content, total))
    }

    async fn is_linked_to_invoice(&self, id: Uuid) -> Result<bool, QuoteError> {
        let linked: bool = db::query!("SELECT EXISTS(SELECT 1 FROM invoice_quote_links WHERE quote_id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        Ok(linked)
    }
}
