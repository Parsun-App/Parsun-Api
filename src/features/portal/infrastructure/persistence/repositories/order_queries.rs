use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{Order, OrderLine, OrderLineAllocation};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::{OrderLineAllocationRow, OrderLineRow, OrderRow};

const ORDER_COLUMNS: &str = "o.id, o.order_number, o.customer_id, o.customer_name, o.customer_rif,
    o.created_by, o.created_by_name, o.status, o.notes, o.subtotal, o.invoice_id, o.invoice_number,
    to_char(o.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
    o.cancelled_reason,
    to_char(o.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(o.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
    (SELECT COUNT(*) FROM order_lines ol WHERE ol.order_id = o.id) AS line_count,
    (EXISTS (SELECT 1 FROM order_lines ol WHERE ol.order_id = o.id)
     AND NOT EXISTS (
        SELECT 1 FROM order_lines ol
        WHERE ol.order_id = o.id AND (
            NOT EXISTS (SELECT 1 FROM order_line_allocations ola WHERE ola.order_line_id = ol.id)
            OR COALESCE((SELECT SUM(ola.allocated) FROM order_line_allocations ola WHERE ola.order_line_id = ol.id), 0) <> ol.quantity
        )
     )) AS stock_assigned";

fn to_domain(row: OrderRow) -> Order {
    Order {
        id: row.id,
        order_number: row.order_number,
        customer_id: row.customer_id,
        customer_name: row.customer_name,
        customer_rif: row.customer_rif,
        created_by: row.created_by,
        created_by_name: row.created_by_name,
        status: row.status,
        notes: row.notes,
        subtotal: row.subtotal,
        invoice_id: row.invoice_id,
        invoice_number: row.invoice_number,
        cancelled_at: row.cancelled_at,
        cancelled_reason: row.cancelled_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
        stock_assigned: row.stock_assigned,
        line_count: row.line_count,
        lines: Vec::new(),
    }
}

fn order_by_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> String {
    let column = match order_by.unwrap_or("createdAt") {
        "orderNumber" => "o.order_number",
        "customerName" => "o.customer_name",
        "status" => "o.status",
        "subtotal" => "o.subtotal",
        _ => "o.created_at",
    };
    let direction = if order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc")) {
        "DESC"
    } else {
        "ASC"
    };
    format!("{column} {direction}")
}

pub async fn list_orders(
    customer_id: Uuid,
    date_from: Option<&str>,
    date_to: Option<&str>,
    status: Option<&str>,
    product_id: Option<Uuid>,
    category_id: Option<Uuid>,
    search: Option<&str>,
    order_by: Option<&str>,
    order_dir: Option<&str>,
    page: i64,
    size: i64,
) -> Result<(Vec<Order>, i64), PortalError> {
    let date_from = date_from.map(str::to_owned);
    let date_to = date_to.map(str::to_owned);
    let status = status.map(str::to_owned);
    let search = search.map(str::to_owned);
    let connection = db::default_connection()?;
    let where_sql = "WHERE o.customer_id = $1
        AND ($2::text IS NULL OR CAST(o.created_at AS date) >= CAST($2 AS date))
        AND ($3::text IS NULL OR CAST(o.created_at AS date) <= CAST($3 AS date))
        AND ($4::text IS NULL OR o.status = ANY(string_to_array($4::text, ',')))
        AND ($5::uuid IS NULL OR EXISTS (SELECT 1 FROM order_lines ol WHERE ol.order_id = o.id AND ol.product_id = $5))
        AND ($6::uuid IS NULL OR EXISTS (
            SELECT 1 FROM order_lines ol JOIN products p ON p.id = ol.product_id
            WHERE ol.order_id = o.id AND p.category_id = $6))
        AND ($7::text IS NULL OR o.order_number ILIKE '%' || $7 || '%' OR o.customer_name ILIKE '%' || $7 || '%')";

    let count_sql = format!("SELECT COUNT(*) FROM orders o {where_sql}");
    let total: i64 = connection
        .query(AssertSqlSafe(count_sql))
        .bind(customer_id)
        .bind(date_from.clone())
        .bind(date_to.clone())
        .bind(status.clone())
        .bind(product_id)
        .bind(category_id)
        .bind(search.clone())
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    let order_by_sql = order_by_fragment(order_by, order_dir);
    let search_order = if search.is_some() {
        "CASE WHEN o.order_number ILIKE $7 || '%' OR o.customer_name ILIKE $7 || '%' THEN 0 ELSE 1 END, "
    } else {
        ""
    };
    let offset = page * size;
    let rows_sql = format!(
        "SELECT {ORDER_COLUMNS} FROM orders o {where_sql} ORDER BY {search_order}{order_by_sql} LIMIT $8 OFFSET $9"
    );
    let rows: Vec<OrderRow> = connection
        .query(AssertSqlSafe(rows_sql))
        .bind(customer_id)
        .bind(date_from)
        .bind(date_to)
        .bind(status)
        .bind(product_id)
        .bind(category_id)
        .bind(search)
        .bind(size)
        .bind(offset)
        .select_as()
        .await?;
    Ok((rows.into_iter().map(to_domain).collect(), total))
}

pub async fn list_all_orders_for_customer(customer_id: Uuid) -> Result<Vec<Order>, PortalError> {
    let connection = db::default_connection()?;
    let sql = format!("SELECT {ORDER_COLUMNS} FROM orders o WHERE o.customer_id = $1 ORDER BY o.created_at DESC");
    let rows: Vec<OrderRow> = connection
        .query(AssertSqlSafe(sql))
        .bind(customer_id)
        .select_as()
        .await?;
    Ok(rows.into_iter().map(to_domain).collect())
}

async fn load_order_lines(order_id: Uuid) -> Result<Vec<OrderLine>, PortalError> {
    let line_rows: Vec<OrderLineRow> = db::query!(
        "SELECT ol.id, ol.order_id, ol.product_id, ol.product_name, ol.product_code,
                COALESCE(ols.category_id, p.category_id) AS category_id,
                ol.quantity, ol.unit_price, ol.line_total, ol.sell_by_lot,
                ol.lot_type, ol.units_per_lot, ol.base_quantity
         FROM order_lines ol
         LEFT JOIN order_line_category_snapshots ols ON ols.order_line_id = ol.id
         LEFT JOIN products p ON p.id = ol.product_id
         WHERE ol.order_id = {order_id}"
    )
    .select_as()
    .await?;
    let allocation_rows: Vec<OrderLineAllocationRow> = db::query!(
        "SELECT ola.order_line_id, ola.warehouse_id,
                w.code AS warehouse_code, w.name AS warehouse_name, ola.allocated,
                COALESCE(ws.quantity - ws.reserved, 0) AS available
         FROM order_line_allocations ola
         JOIN order_lines ol ON ol.id = ola.order_line_id
         LEFT JOIN warehouses w ON w.id = ola.warehouse_id
         LEFT JOIN warehouse_stock ws ON ws.warehouse_id = ola.warehouse_id AND ws.product_id = ol.product_id
         WHERE ol.order_id = {order_id}"
    )
    .select_as()
    .await?;
    let mut allocations: HashMap<Uuid, Vec<OrderLineAllocation>> = HashMap::new();
    for row in allocation_rows {
        allocations
            .entry(row.order_line_id)
            .or_default()
            .push(OrderLineAllocation {
                warehouse_id: row.warehouse_id,
                warehouse_code: row.warehouse_code,
                warehouse_name: row.warehouse_name,
                allocated: row.allocated,
                available: row.available,
            });
    }
    Ok(line_rows
        .into_iter()
        .map(|row| OrderLine {
            id: row.id,
            product_id: row.product_id,
            product_name: row.product_name,
            product_code: row.product_code,
            category_id: row.category_id,
            quantity: row.quantity,
            unit_price: row.unit_price,
            line_total: row.line_total,
            sell_by_lot: row.sell_by_lot,
            lot_type: row.lot_type,
            units_per_lot: row.units_per_lot,
            base_quantity: row.base_quantity,
            allocations: allocations.remove(&row.id).unwrap_or_default(),
        })
        .collect())
}

pub async fn find_order_by_id(id: Uuid) -> Result<Option<Order>, PortalError> {
    let row: Option<OrderRow> = db::query!(
        "SELECT o.id, o.order_number, o.customer_id, o.customer_name, o.customer_rif,
                o.created_by, o.created_by_name, o.status, o.notes, o.subtotal, o.invoice_id, o.invoice_number,
                to_char(o.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                o.cancelled_reason,
                to_char(o.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(o.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                (SELECT COUNT(*) FROM order_lines ol WHERE ol.order_id = o.id) AS line_count,
                (EXISTS (SELECT 1 FROM order_lines ol WHERE ol.order_id = o.id)
                 AND NOT EXISTS (
                    SELECT 1 FROM order_lines ol
                    WHERE ol.order_id = o.id AND (
                        NOT EXISTS (SELECT 1 FROM order_line_allocations ola WHERE ola.order_line_id = ol.id)
                        OR COALESCE((SELECT SUM(ola.allocated) FROM order_line_allocations ola WHERE ola.order_line_id = ol.id), 0) <> ol.quantity
                    )
                 )) AS stock_assigned
         FROM orders o WHERE o.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut order = to_domain(row);
    order.lines = load_order_lines(id).await?;
    order.line_count = order.lines.len() as i64;
    Ok(Some(order))
}

pub async fn next_order_number(year: i32) -> Result<i32, PortalError> {
    let rows = db::query!(
        "INSERT INTO order_number_sequence (year, next_value) VALUES ({year}, 1)
         ON CONFLICT (year) DO UPDATE SET next_value = order_number_sequence.next_value + 1
         RETURNING next_value"
    )
    .insert_returning_all()
    .await?;
    match rows.first() {
        Some(row) => Ok(row.try_get("next_value")?),
        None => Ok(1),
    }
}

async fn insert_order_lines(order: &Order) -> Result<(), PortalError> {
    for line in &order.lines {
        let id = line.id;
        let order_id = order.id;
        let product_id = line.product_id;
        let product_name = &line.product_name;
        let product_code = &line.product_code;
        let quantity = &line.quantity;
        let unit_price = &line.unit_price;
        let line_total = &line.line_total;
        let sell_by_lot = line.sell_by_lot;
        let lot_type = line.lot_type.as_deref();
        let units_per_lot = line.units_per_lot;
        let base_quantity = &line.base_quantity;
        db::query!(
            "INSERT INTO order_lines (id, order_id, product_id, product_name, product_code,
                quantity, unit_price, line_total, sell_by_lot, lot_type, units_per_lot, base_quantity)
             VALUES ({id}, {order_id}, {product_id}, {product_name}, {product_code},
                {quantity}, {unit_price}, {line_total}, {sell_by_lot}, {lot_type}, {units_per_lot}, {base_quantity})"
        )
        .insert()
        .await?;
        if let Some(category_id) = line.category_id {
            let order_line_id = id;
            db::query!(
                "INSERT INTO order_line_category_snapshots (order_line_id, category_id)
                 VALUES ({order_line_id}, {category_id})
                 ON CONFLICT (order_line_id) DO NOTHING"
            )
            .insert()
            .await?;
        }
        for allocation in &line.allocations {
            let allocation_id = Uuid::new_v4();
            let order_line_id = id;
            let warehouse_id = allocation.warehouse_id;
            let allocated = &allocation.allocated;
            db::query!(
                "INSERT INTO order_line_allocations (id, order_line_id, warehouse_id, allocated)
                 VALUES ({allocation_id}, {order_line_id}, {warehouse_id}, {allocated})"
            )
            .insert()
            .await?;
        }
    }
    Ok(())
}

pub async fn insert_order(order: &Order) -> Result<(), PortalError> {
    let id = order.id;
    let order_number = &order.order_number;
    let customer_id = order.customer_id;
    let customer_name = &order.customer_name;
    let customer_rif = &order.customer_rif;
    let created_by = order.created_by;
    let created_by_name = order.created_by_name.as_deref();
    let status = &order.status;
    let notes = order.notes.as_deref();
    let subtotal = &order.subtotal;
    let invoice_id = order.invoice_id;
    let invoice_number = order.invoice_number.as_deref();
    db::query!(
        "INSERT INTO orders (id, order_number, customer_id, customer_name, customer_rif,
            created_by, created_by_name, status, notes, subtotal, invoice_id, invoice_number,
            created_at, updated_at)
         VALUES ({id}, {order_number}, {customer_id}, {customer_name}, {customer_rif},
            {created_by}, {created_by_name}, {status}, {notes}, {subtotal}, {invoice_id}, {invoice_number},
            CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    insert_order_lines(order).await
}

pub async fn replace_order_lines(order: &Order) -> Result<(), PortalError> {
    let order_id = order.id;
    db::query!("DELETE FROM order_lines WHERE order_id = {order_id}")
        .statement()
        .await?;
    insert_order_lines(order).await
}

pub async fn update_order_header(order: &Order) -> Result<(), PortalError> {
    let id = order.id;
    let notes = order.notes.as_deref();
    let subtotal = &order.subtotal;
    db::query!(
        "UPDATE orders SET notes = {notes}, subtotal = {subtotal}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}

pub async fn cancel_order(id: Uuid, reason: &str) -> Result<(), PortalError> {
    db::query!(
        "UPDATE orders SET status = 'CANCELLED', cancelled_at = CURRENT_TIMESTAMP,
                cancelled_reason = {reason}, updated_at = CURRENT_TIMESTAMP
         WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}

pub async fn confirm_order(id: Uuid) -> Result<(), PortalError> {
    db::query!("UPDATE orders SET status = 'CONFIRMED', updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;
    Ok(())
}
