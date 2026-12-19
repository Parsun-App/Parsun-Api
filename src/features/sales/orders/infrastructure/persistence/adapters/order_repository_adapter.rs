use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::sales::orders::domain::{
    entity::{
        order::{Order, OrderListFilters, OrderListProjection},
        order_line::OrderLine,
        order_line_allocation::OrderLineAllocation,
    },
    exceptions::OrderError,
    repository::order_repository::OrderRepository,
};

#[derive(Debug, db::FromRow)]
struct OrderRow {
    id: Uuid,
    order_number: String,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Option<Uuid>,
    created_by_name: Option<String>,
    status: String,
    notes: Option<String>,
    subtotal: f64,
    invoice_id: Option<Uuid>,
    invoice_number: Option<String>,
    cancelled_at: Option<String>,
    cancelled_reason: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct OrderLineRow {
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
struct AllocationRow {
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_code: Option<String>,
    warehouse_name: Option<String>,
    allocated: f64,
    available_stock: f64,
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
struct ListRow {
    id: Uuid,
    order_number: String,
    customer_id: Uuid,
    customer_name: String,
    status: String,
    subtotal: f64,
    line_count: i64,
    invoice_id: Option<Uuid>,
    created_at: String,
    stock_assigned: bool,
}

#[derive(Clone, Default)]
pub struct OrderRepositoryAdapter;

impl OrderRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl OrderRepository for OrderRepositoryAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Order>, OrderError> {
        let row: Option<OrderRow> = db::query!(
            "SELECT o.id, o.order_number, o.customer_id, o.customer_name, o.customer_rif,
                    o.created_by, o.created_by_name, o.status, o.notes,
                    o.subtotal::float8 AS subtotal, o.invoice_id, o.invoice_number,
                    to_char(o.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                    o.cancelled_reason,
                    to_char(o.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(o.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM orders o WHERE o.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };

        let line_rows: Vec<OrderLineRow> = db::query!(
            "SELECT ol.id, ol.product_id, ol.product_name, ol.product_code,
                    s.category_id,
                    ol.quantity::float8 AS quantity,
                    ol.unit_price::float8 AS unit_price,
                    ol.line_total::float8 AS line_total,
                    ol.sell_by_lot, ol.lot_type, ol.units_per_lot,
                    ol.base_quantity::float8 AS base_quantity
             FROM order_lines ol
             LEFT JOIN order_line_category_snapshots s ON s.order_line_id = ol.id
             WHERE ol.order_id = {id}
             ORDER BY ol.product_code, ol.id"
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
                                  LIMIT 1), 0)::float8 AS available_stock
                 FROM order_line_allocations a
                 LEFT JOIN warehouses w ON w.id = a.warehouse_id
                 WHERE a.order_line_id = {line_id}
                 ORDER BY a.id"
            )
            .select_as()
            .await?;
            let allocations = allocation_rows
                .into_iter()
                .map(|allocation| {
                    OrderLineAllocation::reconstitute(
                        allocation.id,
                        allocation.warehouse_id,
                        allocation.warehouse_code,
                        allocation.warehouse_name,
                        allocation.allocated,
                        allocation.available_stock,
                    )
                })
                .collect();
            let mut line = OrderLine::reconstitute(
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
            let stock_rows: Vec<StockRow> = db::query!(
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
                stock_rows
                    .into_iter()
                    .map(
                        |stock| crate::features::sales::orders::domain::entity::order_line::WarehouseStockItem {
                            warehouse_id: stock.warehouse_id,
                            warehouse_code: stock.warehouse_code,
                            warehouse_name: stock.warehouse_name,
                            quantity: stock.quantity,
                            reserved: stock.reserved,
                            available: stock.available,
                        },
                    )
                    .collect(),
            );
            lines.push(line);
        }

        Ok(Some(Order::reconstitute(
            row.id,
            row.order_number,
            row.customer_id,
            row.customer_name,
            row.customer_rif,
            row.created_by,
            row.created_by_name,
            row.status,
            row.notes,
            row.subtotal,
            row.invoice_id,
            row.invoice_number,
            row.cancelled_at,
            row.cancelled_reason,
            lines,
            row.created_at,
            row.updated_at,
        )))
    }

    async fn save(&self, order: &Order) -> Result<Order, OrderError> {
        let id = order.id();
        let order_number = order.order_number().to_owned();
        let customer_id = order.customer_id();
        let customer_name = order.customer_name().to_owned();
        let customer_rif = order.customer_rif().to_owned();
        let created_by = order.created_by();
        let created_by_name = order.created_by_name().map(str::to_owned);
        let status = order.status().to_owned();
        let notes = order.notes().map(str::to_owned);
        let subtotal = order.subtotal();
        let invoice_id = order.invoice_id();
        let invoice_number = order.invoice_number().map(str::to_owned);
        let cancelled_reason = order.cancelled_reason().map(str::to_owned);

        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM orders WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);

        if exists {
            db::query!(
                "UPDATE orders SET order_number = {order_number}, customer_id = {customer_id},
                        customer_name = {customer_name}, customer_rif = {customer_rif},
                        created_by = {created_by}, created_by_name = {created_by_name},
                        status = {status}, notes = {notes}, subtotal = {subtotal}::numeric,
                        invoice_id = {invoice_id}, invoice_number = {invoice_number},
                        cancelled_reason = {cancelled_reason},
                        cancelled_at = CASE WHEN {status} = 'CANCELLED' THEN COALESCE(cancelled_at, CURRENT_TIMESTAMP) ELSE cancelled_at END,
                        updated_at = CURRENT_TIMESTAMP
                 WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO orders (id, order_number, customer_id, customer_name, customer_rif,
                                     created_by, created_by_name, status, notes, subtotal,
                                     invoice_id, invoice_number, cancelled_at, cancelled_reason,
                                     created_at, updated_at)
                 VALUES ({id}, {order_number}, {customer_id}, {customer_name}, {customer_rif},
                         {created_by}, {created_by_name}, {status}, {notes}, {subtotal}::numeric,
                         {invoice_id}, {invoice_number},
                         CASE WHEN {status} = 'CANCELLED' THEN CURRENT_TIMESTAMP ELSE NULL END,
                         {cancelled_reason}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        db::query!(
            "DELETE FROM order_line_allocations
             WHERE order_line_id IN (SELECT id FROM order_lines WHERE order_id = {id})"
        )
        .delete()
        .await?;
        db::query!(
            "DELETE FROM order_line_category_snapshots
             WHERE order_line_id IN (SELECT id FROM order_lines WHERE order_id = {id})"
        )
        .delete()
        .await?;
        db::query!("DELETE FROM order_lines WHERE order_id = {id}")
            .delete()
            .await?;

        for line in order.lines() {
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
                "INSERT INTO order_lines (id, order_id, product_id, product_name, product_code,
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
                    "INSERT INTO order_line_category_snapshots (order_line_id, category_id)
                     VALUES ({line_id}, {category_id})"
                )
                .insert()
                .await?;
            }

            for allocation in line.allocations() {
                let allocation_id = allocation.id();
                let warehouse_id = allocation.warehouse_id();
                let allocated = allocation.allocated();
                db::query!(
                    "INSERT INTO order_line_allocations (id, order_line_id, warehouse_id, allocated)
                     VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocated}::numeric)"
                )
                .insert()
                .await?;
            }
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| OrderError::Infrastructure("Unable to save order".into()))
    }

    async fn delete_by_id(&self, id: Uuid) -> Result<(), OrderError> {
        db::query!(
            "DELETE FROM order_line_allocations
             WHERE order_line_id IN (SELECT id FROM order_lines WHERE order_id = {id})"
        )
        .delete()
        .await?;
        db::query!(
            "DELETE FROM order_line_category_snapshots
             WHERE order_line_id IN (SELECT id FROM order_lines WHERE order_id = {id})"
        )
        .delete()
        .await?;
        db::query!("DELETE FROM order_lines WHERE order_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM invoice_order_links WHERE order_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM orders WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, OrderError> {
        let next: Option<i32> = db::query!(
            "INSERT INTO order_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = order_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        Ok(next.unwrap_or(1))
    }

    async fn find_page(&self, filters: &OrderListFilters) -> Result<(Vec<OrderListProjection>, i64), OrderError> {
        let search_pattern = filters.search.as_ref().map(|term| {
            let trimmed = term.trim().to_lowercase();
            format!("%{}%", trimmed)
        });
        let from_date = filters.date_from.clone();
        let to_date = filters.date_to.clone();
        let customer_id = filters.customer_id;
        let status = filters.status.clone();
        let product_id = filters.product_id;
        let category_id = filters.category_id;

        let mut where_sql = String::from(
            "WHERE ($1::date IS NULL OR o.created_at >= $1::date)
              AND ($2::date IS NULL OR o.created_at < ($2::date + INTERVAL '1 day'))
              AND ($3::uuid IS NULL OR o.customer_id = $3::uuid)
              AND (
                    ($4::text IS NULL AND o.status IN ('DRAFT', 'CUSTOMER_DRAFT'))
                    OR $4::text = 'ALL'
                    OR ($4::text = 'DRAFTS' AND o.status IN ('DRAFT', 'CUSTOMER_DRAFT'))
                    OR ($4::text = o.status)
                    OR o.status = ANY(string_to_array($4::text, ','))
              )
              AND ($5::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM order_lines ol WHERE ol.order_id = o.id AND ol.product_id = $5::uuid
              ))
              AND ($6::uuid IS NULL OR EXISTS (
                    SELECT 1 FROM order_lines ol
                    LEFT JOIN order_line_category_snapshots s ON s.order_line_id = ol.id
                    LEFT JOIN products p ON p.id = ol.product_id
                    WHERE ol.order_id = o.id
                      AND (s.category_id = $6::uuid OR p.category_id = $6::uuid)
              ))
              AND ($7::text IS NULL OR o.order_number ILIKE $7::text OR o.customer_name ILIKE $7::text)
        ",
        );
        if filters.require_stock_assigned_customer_draft {
            where_sql.push_str(
                " AND (o.status <> 'CUSTOMER_DRAFT' OR (
                    (SELECT COUNT(*) FROM order_lines ol WHERE ol.order_id = o.id) > 0
                    AND NOT EXISTS (
                        SELECT 1 FROM order_lines ol WHERE ol.order_id = o.id
                        AND (
                            NOT EXISTS (SELECT 1 FROM order_line_allocations a WHERE a.order_line_id = ol.id)
                            OR COALESCE((SELECT SUM(a.allocated) FROM order_line_allocations a WHERE a.order_line_id = ol.id), 0) <> ol.quantity
                        )
                    )
                ))",
            );
        }

        let order_fragment = order_fragment(&filters.order_by, &filters.order_dir);
        let search_order = if filters.search.is_some() {
            "CASE WHEN o.order_number ILIKE substring($7::text from 2) OR o.customer_name ILIKE substring($7::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM orders o {where_sql}");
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
            "SELECT o.id, o.order_number, o.customer_id, o.customer_name, o.status,
                    o.subtotal::float8 AS subtotal,
                    COALESCE((SELECT COUNT(*) FROM order_lines ol WHERE ol.order_id = o.id), 0)::bigint AS line_count,
                    o.invoice_id,
                    to_char(o.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    ((SELECT COUNT(*) FROM order_lines ol WHERE ol.order_id = o.id) > 0
                     AND NOT EXISTS (
                        SELECT 1 FROM order_lines ol WHERE ol.order_id = o.id
                        AND (
                            NOT EXISTS (SELECT 1 FROM order_line_allocations a WHERE a.order_line_id = ol.id)
                            OR COALESCE((SELECT SUM(a.allocated) FROM order_line_allocations a WHERE a.order_line_id = ol.id), 0) <> ol.quantity
                        )
                     )) AS stock_assigned
             FROM orders o {where_sql} ORDER BY {search_order}{order_fragment} LIMIT $8 OFFSET $9"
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
            .map(|row| OrderListProjection {
                id: row.id,
                order_number: row.order_number,
                customer_id: row.customer_id,
                customer_name: row.customer_name,
                status: row.status,
                subtotal: row.subtotal,
                line_count: row.line_count,
                invoice_id: row.invoice_id,
                created_at: row.created_at,
                stock_assigned: row.stock_assigned,
            })
            .collect();
        Ok((content, total))
    }
}

fn order_fragment(order_by: &str, order_dir: &str) -> String {
    let direction = if order_dir.eq_ignore_ascii_case("desc") {
        "DESC"
    } else {
        "ASC"
    };
    let column = match order_by {
        "orderNumber" => "o.order_number",
        "customerName" => "o.customer_name",
        "status" => "o.status",
        "subtotal" => "o.subtotal",
        _ => "o.created_at",
    };
    format!("{column} {direction}, o.id {direction}")
}
