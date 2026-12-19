use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{Quote, QuoteAllocation, QuoteLine, WarehouseStockInfo};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::{
    QuoteAllocationRow, QuoteLineRow, QuoteRow, WarehouseStockInfoRow,
};

const QUOTE_COLUMNS: &str = "q.id, q.quote_number, q.customer_id, q.customer_name, q.customer_rif,
    q.created_by, q.created_by_name, q.status,
    to_char(q.expiry_date, 'YYYY-MM-DD') AS expiry_date,
    q.notes, q.subtotal, q.order_id, q.order_number, q.invoice_id, q.invoice_number,
    to_char(q.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
    q.cancelled_reason,
    to_char(q.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(q.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
    (EXISTS (SELECT 1 FROM quote_lines ql WHERE ql.quote_id = q.id)
     AND NOT EXISTS (
        SELECT 1 FROM quote_lines ql
        WHERE ql.quote_id = q.id AND (
            NOT EXISTS (SELECT 1 FROM quote_allocations qa WHERE qa.quote_line_id = ql.id)
            OR COALESCE((SELECT SUM(qa.allocated_quantity) FROM quote_allocations qa WHERE qa.quote_line_id = ql.id), 0) <> ql.quantity
        )
     )) AS stock_assigned";

fn to_domain(row: QuoteRow) -> Quote {
    Quote {
        id: row.id,
        quote_number: row.quote_number,
        customer_id: row.customer_id,
        customer_name: row.customer_name,
        customer_rif: row.customer_rif,
        created_by: row.created_by,
        created_by_name: row.created_by_name,
        status: row.status,
        expiry_date: row.expiry_date,
        notes: row.notes,
        subtotal: row.subtotal,
        order_id: row.order_id,
        order_number: row.order_number,
        invoice_id: row.invoice_id,
        invoice_number: row.invoice_number,
        cancelled_at: row.cancelled_at,
        cancelled_reason: row.cancelled_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
        stock_assigned: row.stock_assigned,
        lines: Vec::new(),
    }
}

fn order_by_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> String {
    let column = match order_by.unwrap_or("createdAt") {
        "quoteNumber" => "q.quote_number",
        "customerName" => "q.customer_name",
        "status" => "q.status",
        "subtotal" => "q.subtotal",
        _ => "q.created_at",
    };
    let direction = if order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc")) {
        "DESC"
    } else {
        "ASC"
    };
    format!("{column} {direction}")
}

pub async fn list_quotes(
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
) -> Result<(Vec<Quote>, i64), PortalError> {
    let date_from = date_from.map(str::to_owned);
    let date_to = date_to.map(str::to_owned);
    let status = status.map(str::to_owned);
    let search = search.map(str::to_owned);
    let connection = db::default_connection()?;
    let where_sql = "WHERE q.customer_id = $1
        AND ($2::text IS NULL OR CAST(q.created_at AS date) >= CAST($2 AS date))
        AND ($3::text IS NULL OR CAST(q.created_at AS date) <= CAST($3 AS date))
        AND ($4::text IS NULL OR q.status = ANY(string_to_array($4::text, ',')))
        AND ($5::uuid IS NULL OR EXISTS (SELECT 1 FROM quote_lines ql WHERE ql.quote_id = q.id AND ql.product_id = $5))
        AND ($6::uuid IS NULL OR EXISTS (
            SELECT 1 FROM quote_lines ql JOIN products p ON p.id = ql.product_id
            WHERE ql.quote_id = q.id AND p.category_id = $6))
        AND ($7::text IS NULL OR q.quote_number ILIKE '%' || $7 || '%'
             OR q.customer_name ILIKE '%' || $7 || '%'
             OR q.customer_rif ILIKE '%' || $7 || '%')";

    let count_sql = format!("SELECT COUNT(*) FROM quotes q {where_sql}");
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
        "CASE WHEN q.quote_number ILIKE $7 || '%' OR q.customer_name ILIKE $7 || '%' OR q.customer_rif ILIKE $7 || '%' THEN 0 ELSE 1 END, "
    } else {
        ""
    };
    let offset = page * size;
    let rows_sql = format!(
        "SELECT {QUOTE_COLUMNS} FROM quotes q {where_sql} ORDER BY {search_order}{order_by_sql} LIMIT $8 OFFSET $9"
    );
    let rows: Vec<QuoteRow> = connection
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

pub async fn list_all_quotes_for_customer(customer_id: Uuid) -> Result<Vec<Quote>, PortalError> {
    let connection = db::default_connection()?;
    let sql = format!("SELECT {QUOTE_COLUMNS} FROM quotes q WHERE q.customer_id = $1 ORDER BY q.created_at DESC");
    let rows: Vec<QuoteRow> = connection
        .query(AssertSqlSafe(sql))
        .bind(customer_id)
        .select_as()
        .await?;
    Ok(rows.into_iter().map(to_domain).collect())
}

async fn load_quote_lines(quote_id: Uuid) -> Result<Vec<QuoteLine>, PortalError> {
    let line_rows: Vec<QuoteLineRow> = db::query!(
        "SELECT ql.id, ql.quote_id, ql.product_id, ql.product_name, ql.product_code,
                COALESCE(qls.category_id, p.category_id) AS category_id,
                ql.quantity, ql.unit_price, ql.line_total, ql.sell_by_lot,
                ql.lot_type, ql.units_per_lot, ql.base_quantity
         FROM quote_lines ql
         LEFT JOIN quote_line_category_snapshots qls ON qls.quote_line_id = ql.id
         LEFT JOIN products p ON p.id = ql.product_id
         WHERE ql.quote_id = {quote_id}"
    )
    .select_as()
    .await?;
    let allocation_rows: Vec<QuoteAllocationRow> = db::query!(
        "SELECT qa.id, qa.quote_line_id, qa.warehouse_id, qa.warehouse_name, qa.allocated_quantity
         FROM quote_allocations qa
         WHERE qa.quote_id = {quote_id}"
    )
    .select_as()
    .await?;
    let mut allocations: HashMap<Uuid, Vec<QuoteAllocation>> = HashMap::new();
    for row in allocation_rows {
        allocations.entry(row.quote_line_id).or_default().push(QuoteAllocation {
            id: row.id,
            warehouse_id: row.warehouse_id,
            warehouse_name: row.warehouse_name,
            allocated_quantity: row.allocated_quantity,
        });
    }
    let mut lines = Vec::with_capacity(line_rows.len());
    for row in line_rows {
        let product_id = row.product_id;
        let stock_rows: Vec<WarehouseStockInfoRow> = db::query!(
            "SELECT ws.product_id, w.id AS warehouse_id, w.name AS warehouse_name,
                    (ws.quantity - ws.reserved) AS available
             FROM warehouse_stock ws
             JOIN warehouses w ON w.id = ws.warehouse_id
             WHERE ws.product_id = {product_id} AND (ws.quantity - ws.reserved) > 0"
        )
        .select_as()
        .await?;
        let warehouse_stocks = stock_rows
            .into_iter()
            .map(|stock| WarehouseStockInfo {
                warehouse_id: stock.warehouse_id,
                warehouse_name: stock.warehouse_name,
                available: stock.available,
            })
            .collect();
        lines.push(QuoteLine {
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
            warehouse_stocks,
        });
    }
    Ok(lines)
}

pub async fn find_quote_by_id(id: Uuid) -> Result<Option<Quote>, PortalError> {
    let row: Option<QuoteRow> = db::query!(
        "SELECT q.id, q.quote_number, q.customer_id, q.customer_name, q.customer_rif,
                q.created_by, q.created_by_name, q.status,
                to_char(q.expiry_date, 'YYYY-MM-DD') AS expiry_date,
                q.notes, q.subtotal, q.order_id, q.order_number, q.invoice_id, q.invoice_number,
                to_char(q.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                q.cancelled_reason,
                to_char(q.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(q.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                (EXISTS (SELECT 1 FROM quote_lines ql WHERE ql.quote_id = q.id)
                 AND NOT EXISTS (
                    SELECT 1 FROM quote_lines ql
                    WHERE ql.quote_id = q.id AND (
                        NOT EXISTS (SELECT 1 FROM quote_allocations qa WHERE qa.quote_line_id = ql.id)
                        OR COALESCE((SELECT SUM(qa.allocated_quantity) FROM quote_allocations qa WHERE qa.quote_line_id = ql.id), 0) <> ql.quantity
                    )
                 )) AS stock_assigned
         FROM quotes q WHERE q.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut quote = to_domain(row);
    quote.lines = load_quote_lines(id).await?;
    Ok(Some(quote))
}

pub async fn next_quote_number(year: i32) -> Result<i32, PortalError> {
    let rows = db::query!(
        "INSERT INTO quote_number_sequence (year, next_value) VALUES ({year}, 1)
         ON CONFLICT (year) DO UPDATE SET next_value = quote_number_sequence.next_value + 1
         RETURNING next_value"
    )
    .insert_returning_all()
    .await?;
    match rows.first() {
        Some(row) => Ok(row.try_get("next_value")?),
        None => Ok(1),
    }
}

async fn insert_quote_lines(quote: &Quote) -> Result<(), PortalError> {
    for line in &quote.lines {
        let id = line.id;
        let quote_id = quote.id;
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
            "INSERT INTO quote_lines (id, quote_id, product_id, product_name, product_code,
                quantity, unit_price, line_total, sell_by_lot, lot_type, units_per_lot, base_quantity)
             VALUES ({id}, {quote_id}, {product_id}, {product_name}, {product_code},
                {quantity}, {unit_price}, {line_total}, {sell_by_lot}, {lot_type}, {units_per_lot}, {base_quantity})"
        )
        .insert()
        .await?;
        if let Some(category_id) = line.category_id {
            let quote_line_id = id;
            db::query!(
                "INSERT INTO quote_line_category_snapshots (quote_line_id, category_id)
                 VALUES ({quote_line_id}, {category_id})
                 ON CONFLICT (quote_line_id) DO NOTHING"
            )
            .insert()
            .await?;
        }
        for allocation in &line.allocations {
            let allocation_id = Uuid::new_v4();
            let quote_line_id = id;
            let warehouse_id = allocation.warehouse_id;
            let warehouse_name = &allocation.warehouse_name;
            let allocated_quantity = &allocation.allocated_quantity;
            db::query!(
                "INSERT INTO quote_allocations (id, quote_id, quote_line_id, product_id, warehouse_id, warehouse_name, allocated_quantity)
                 VALUES ({allocation_id}, {quote_id}, {quote_line_id}, {product_id}, {warehouse_id}, {warehouse_name}, {allocated_quantity})"
            )
            .insert()
            .await?;
        }
    }
    Ok(())
}

pub async fn insert_quote(quote: &Quote) -> Result<(), PortalError> {
    let id = quote.id;
    let quote_number = &quote.quote_number;
    let customer_id = quote.customer_id;
    let customer_name = &quote.customer_name;
    let customer_rif = &quote.customer_rif;
    let created_by = quote.created_by;
    let created_by_name = quote.created_by_name.as_deref();
    let status = &quote.status;
    let expiry_date = quote.expiry_date.as_deref();
    let notes = quote.notes.as_deref();
    let subtotal = &quote.subtotal;
    let order_id = quote.order_id;
    let order_number = quote.order_number.as_deref();
    let invoice_id = quote.invoice_id;
    let invoice_number = quote.invoice_number.as_deref();
    db::query!(
        "INSERT INTO quotes (id, quote_number, customer_id, customer_name, customer_rif,
            created_by, created_by_name, status, expiry_date, notes, subtotal,
            order_id, order_number, invoice_id, invoice_number, created_at, updated_at)
         VALUES ({id}, {quote_number}, {customer_id}, {customer_name}, {customer_rif},
            {created_by}, {created_by_name}, {status},
            CAST({expiry_date} AS date), {notes}, {subtotal},
            {order_id}, {order_number}, {invoice_id}, {invoice_number},
            CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    insert_quote_lines(quote).await
}

pub async fn replace_quote_lines(quote: &Quote) -> Result<(), PortalError> {
    let quote_id = quote.id;
    db::query!("DELETE FROM quote_lines WHERE quote_id = {quote_id}")
        .statement()
        .await?;
    insert_quote_lines(quote).await
}

pub async fn update_quote_header(quote: &Quote) -> Result<(), PortalError> {
    let id = quote.id;
    let notes = quote.notes.as_deref();
    let subtotal = &quote.subtotal;
    db::query!(
        "UPDATE quotes SET notes = {notes}, subtotal = {subtotal}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}

pub async fn cancel_quote(id: Uuid, reason: &str) -> Result<(), PortalError> {
    db::query!(
        "UPDATE quotes SET status = 'CANCELLED', cancelled_at = CURRENT_TIMESTAMP,
                cancelled_reason = {reason}, updated_at = CURRENT_TIMESTAMP
         WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}

pub async fn mark_quote_converted(id: Uuid, order_id: Uuid, order_number: &str) -> Result<(), PortalError> {
    db::query!(
        "UPDATE quotes SET status = 'CONVERTED_TO_ORDER', order_id = {order_id},
                order_number = {order_number}, updated_at = CURRENT_TIMESTAMP
         WHERE id = {id}"
    )
    .update()
    .await?;
    Ok(())
}
