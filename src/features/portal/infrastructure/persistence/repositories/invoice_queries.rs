use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{Invoice, InvoiceLine, InvoiceLineAllocation};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::{
    InvoiceAllocationRow, InvoiceLineRow, InvoiceRow,
};

const INVOICE_COLUMNS: &str = "i.id, i.invoice_number, i.customer_id, i.customer_name, i.customer_rif,
    i.created_by, i.created_by_name, i.order_id, i.order_number, i.status, i.payment_type, i.notes,
    i.subtotal, i.returned_total, i.return_status,
    COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0) AS credit_applied,
    COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0) AS debit_applied,
    COALESCE((SELECT SUM(pa.allocated_amount) FROM payment_allocations pa
        JOIN payments pay ON pay.id = pa.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED')
        WHERE pa.invoice_id = i.id), 0) AS paid_amount,
    (COALESCE((SELECT SUM(pt.amount) FROM payment_targets pt
                          JOIN payments p ON p.id = pt.payment_id
                          WHERE p.customer_id = i.customer_id AND p.status = 'PENDING' AND pt.invoice_id = i.id), 0)
                + COALESCE((SELECT SUM(p.amount) FROM payments p
                          WHERE p.customer_id = i.customer_id AND p.status = 'PENDING' AND p.target_invoice_id = i.id
                            AND NOT EXISTS (SELECT 1 FROM payment_targets ptx WHERE ptx.payment_id = p.id)), 0)) AS pending_approval_amount,
    to_char(i.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
    i.cancelled_reason,
    to_char(i.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(i.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
    to_char(i.issue_date, 'YYYY-MM-DD') AS issue_date,
    to_char(i.due_date, 'YYYY-MM-DD') AS due_date";

fn to_domain(row: InvoiceRow) -> Invoice {
    Invoice {
        id: row.id,
        invoice_number: row.invoice_number,
        customer_id: row.customer_id,
        customer_name: row.customer_name,
        customer_rif: row.customer_rif,
        created_by: row.created_by,
        created_by_name: row.created_by_name,
        order_id: row.order_id,
        order_number: row.order_number,
        status: row.status,
        payment_type: row.payment_type,
        notes: row.notes,
        subtotal: row.subtotal,
        returned_total: row.returned_total,
        return_status: row.return_status,
        credit_applied: row.credit_applied,
        debit_applied: row.debit_applied,
        paid_amount: row.paid_amount,
        pending_approval_amount: row.pending_approval_amount,
        cancelled_at: row.cancelled_at,
        cancelled_reason: row.cancelled_reason,
        created_at: row.created_at,
        updated_at: row.updated_at,
        issue_date: row.issue_date,
        due_date: row.due_date,
        lines: Vec::new(),
    }
}

fn order_by_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> String {
    let column = match order_by.unwrap_or("createdAt") {
        "invoiceNumber" => "i.invoice_number",
        "customerName" => "i.customer_name",
        "status" => "i.status",
        "subtotal" => "i.subtotal",
        "issueDate" => "i.issue_date",
        "dueDate" => "i.due_date",
        _ => "i.created_at",
    };
    let direction = if order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc")) {
        "DESC"
    } else {
        "ASC"
    };
    format!("{column} {direction}")
}

pub async fn list_invoices(
    customer_id: Uuid,
    date_from: Option<&str>,
    date_to: Option<&str>,
    statuses: &[String],
    return_status: Option<&[String]>,
    product_id: Option<Uuid>,
    category_id: Option<Uuid>,
    search: Option<&str>,
    order_by: Option<&str>,
    order_dir: Option<&str>,
    page: i64,
    size: i64,
) -> Result<(Vec<Invoice>, i64), PortalError> {
    let date_from = date_from.map(str::to_owned);
    let date_to = date_to.map(str::to_owned);
    let statuses_json = serde_json::to_string(statuses).unwrap_or_else(|_| "[]".into());
    let return_status_json = return_status.map(|items| serde_json::to_string(items).unwrap_or_else(|_| "[]".into()));
    let search = search.map(str::to_owned);
    let connection = db::default_connection()?;
    let where_sql = "WHERE i.customer_id = $1
        AND ($2::text IS NULL OR i.issue_date >= CAST($2 AS date))
        AND ($3::text IS NULL OR i.issue_date <= CAST($3 AS date))
        AND (jsonb_array_length($4::jsonb) = 0 OR i.status IN (SELECT jsonb_array_elements_text($4::jsonb)))
        AND ($5::text IS NULL OR COALESCE(i.return_status, 'NONE') IN (SELECT jsonb_array_elements_text($5::jsonb)))
        AND ($6::uuid IS NULL OR EXISTS (SELECT 1 FROM invoice_lines il WHERE il.invoice_id = i.id AND il.product_id = $6))
        AND ($7::uuid IS NULL OR EXISTS (
            SELECT 1 FROM invoice_lines il JOIN products p ON p.id = il.product_id
            WHERE il.invoice_id = i.id AND p.category_id = $7))
        AND ($8::text IS NULL OR i.invoice_number ILIKE '%' || $8 || '%' OR i.customer_name ILIKE '%' || $8 || '%')";

    let count_sql = format!("SELECT COUNT(*) FROM invoices i {where_sql}");
    let total: i64 = connection
        .query(AssertSqlSafe(count_sql))
        .bind(customer_id)
        .bind(date_from.clone())
        .bind(date_to.clone())
        .bind(statuses_json.clone())
        .bind(return_status_json.clone())
        .bind(product_id)
        .bind(category_id)
        .bind(search.clone())
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    let order_by_sql = order_by_fragment(order_by, order_dir);
    let search_order = if search.is_some() {
        "CASE WHEN i.invoice_number ILIKE $8 || '%' OR i.customer_name ILIKE $8 || '%' THEN 0 ELSE 1 END, "
    } else {
        ""
    };
    let offset = page * size;
    let rows_sql = format!(
        "SELECT {INVOICE_COLUMNS} FROM invoices i {where_sql} ORDER BY {search_order}{order_by_sql} LIMIT $9 OFFSET $10"
    );
    let rows: Vec<InvoiceRow> = connection
        .query(AssertSqlSafe(rows_sql))
        .bind(customer_id)
        .bind(date_from)
        .bind(date_to)
        .bind(statuses_json)
        .bind(return_status_json)
        .bind(product_id)
        .bind(category_id)
        .bind(search)
        .bind(size)
        .bind(offset)
        .select_as()
        .await?;
    Ok((rows.into_iter().map(to_domain).collect(), total))
}

pub async fn list_invoices_for_dashboard(customer_id: Uuid, statuses: &[String]) -> Result<Vec<Invoice>, PortalError> {
    let statuses_json = serde_json::to_string(statuses).unwrap_or_else(|_| "[]".into());
    let connection = db::default_connection()?;
    let sql = format!(
        "SELECT {INVOICE_COLUMNS} FROM invoices i
         WHERE i.customer_id = $1
           AND i.status IN (SELECT jsonb_array_elements_text($2::jsonb))
         ORDER BY i.created_at DESC"
    );
    let rows: Vec<InvoiceRow> = connection
        .query(AssertSqlSafe(sql))
        .bind(customer_id)
        .bind(statuses_json)
        .select_as()
        .await?;
    Ok(rows.into_iter().map(to_domain).collect())
}

pub async fn find_invoice_by_id(id: Uuid) -> Result<Option<Invoice>, PortalError> {
    let row: Option<InvoiceRow> = db::query!(
        "SELECT i.id, i.invoice_number, i.customer_id, i.customer_name, i.customer_rif,
                i.created_by, i.created_by_name, i.order_id, i.order_number, i.status, i.payment_type, i.notes,
                i.subtotal, i.returned_total, i.return_status,
                COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0) AS credit_applied,
                COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0) AS debit_applied,
                COALESCE((SELECT SUM(pa.allocated_amount) FROM payment_allocations pa
                    JOIN payments pay ON pay.id = pa.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED')
                    WHERE pa.invoice_id = i.id), 0) AS paid_amount,
                (COALESCE((SELECT SUM(pt.amount) FROM payment_targets pt
                          JOIN payments p ON p.id = pt.payment_id
                          WHERE p.customer_id = i.customer_id AND p.status = 'PENDING' AND pt.invoice_id = i.id), 0)
                + COALESCE((SELECT SUM(p.amount) FROM payments p
                          WHERE p.customer_id = i.customer_id AND p.status = 'PENDING' AND p.target_invoice_id = i.id
                            AND NOT EXISTS (SELECT 1 FROM payment_targets ptx WHERE ptx.payment_id = p.id)), 0)) AS pending_approval_amount,
                to_char(i.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                i.cancelled_reason,
                to_char(i.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(i.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                to_char(i.issue_date, 'YYYY-MM-DD') AS issue_date,
                to_char(i.due_date, 'YYYY-MM-DD') AS due_date
         FROM invoices i WHERE i.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut invoice = to_domain(row);
    let line_rows: Vec<InvoiceLineRow> = db::query!(
        "SELECT id, invoice_id, product_id, product_name, product_code, quantity, returned_quantity,
                unit_price, line_total, sell_by_lot, lot_type, units_per_lot, base_quantity
         FROM invoice_lines WHERE invoice_id = {id}"
    )
    .select_as()
    .await?;
    let allocation_rows: Vec<InvoiceAllocationRow> = db::query!(
        "SELECT ila.id, ila.invoice_line_id, ila.warehouse_id,
                w.code AS warehouse_code, w.name AS warehouse_name,
                COALESCE(ws.quantity - ws.reserved, 0) AS available, ila.allocated
         FROM invoice_line_allocations ila
         JOIN invoice_lines il ON il.id = ila.invoice_line_id
         LEFT JOIN warehouses w ON w.id = ila.warehouse_id
         LEFT JOIN warehouse_stock ws ON ws.warehouse_id = ila.warehouse_id AND ws.product_id = il.product_id
         WHERE il.invoice_id = {id}"
    )
    .select_as()
    .await?;
    let mut allocations: HashMap<Uuid, Vec<InvoiceLineAllocation>> = HashMap::new();
    for row in allocation_rows {
        allocations
            .entry(row.invoice_line_id)
            .or_default()
            .push(InvoiceLineAllocation {
                id: row.id,
                warehouse_id: row.warehouse_id,
                warehouse_code: row.warehouse_code,
                warehouse_name: row.warehouse_name,
                available: row.available,
                allocated: row.allocated,
            });
    }
    invoice.lines = line_rows
        .into_iter()
        .map(|row| InvoiceLine {
            id: row.id,
            product_id: row.product_id,
            product_name: row.product_name,
            product_code: row.product_code,
            quantity: row.quantity,
            returned_quantity: row.returned_quantity,
            unit_price: row.unit_price,
            line_total: row.line_total,
            sell_by_lot: row.sell_by_lot,
            lot_type: row.lot_type,
            units_per_lot: row.units_per_lot,
            base_quantity: row.base_quantity,
            allocations: allocations.remove(&row.id).unwrap_or_default(),
        })
        .collect();
    Ok(Some(invoice))
}
