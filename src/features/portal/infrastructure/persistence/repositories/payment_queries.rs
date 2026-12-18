use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{InvoiceBalance, Payment, PaymentMethod};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::{BalanceRow, PaymentMethodRow, PaymentRow};

const PAYMENT_COLUMNS: &str = "p.id, p.payment_number, p.customer_id, p.amount, p.payment_method_id,
    pm.name AS payment_method_name, p.source, p.reference_number,
    to_char(p.payment_date, 'YYYY-MM-DD') AS payment_date,
    p.notes, p.status, p.applied_amount, p.created_by, p.created_by_name,
    to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
    p.cancelled_reason, p.verified_by, p.verified_by_name,
    to_char(p.verified_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS verified_at,
    p.target_invoice_id, p.voucher_path";

fn to_domain(row: PaymentRow) -> Payment {
    Payment {
        id: row.id,
        payment_number: row.payment_number,
        customer_id: row.customer_id,
        amount: row.amount,
        payment_method_id: row.payment_method_id,
        payment_method_name: row.payment_method_name,
        source: row.source,
        reference_number: row.reference_number,
        payment_date: row.payment_date,
        notes: row.notes,
        status: row.status,
        applied_amount: row.applied_amount,
        created_by: row.created_by,
        created_by_name: row.created_by_name,
        created_at: row.created_at,
        updated_at: row.updated_at,
        cancelled_reason: row.cancelled_reason,
        verified_by: row.verified_by,
        verified_by_name: row.verified_by_name,
        verified_at: row.verified_at,
        target_invoice_id: row.target_invoice_id,
        voucher_path: row.voucher_path,
    }
}

fn order_by_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> String {
    let column = match order_by.unwrap_or("createdAt") {
        "paymentNumber" => "p.payment_number",
        "paymentDate" => "p.payment_date",
        "status" => "p.status",
        "amount" => "p.amount",
        _ => "p.created_at",
    };
    let direction = if order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc")) {
        "DESC"
    } else {
        "ASC"
    };
    format!("{column} {direction}")
}

pub async fn list_payments(
    customer_id: Uuid,
    date_from: Option<&str>,
    date_to: Option<&str>,
    _payment_type: Option<&str>,
    status: Option<&str>,
    search: Option<&str>,
    order_by: Option<&str>,
    order_dir: Option<&str>,
    page: i64,
    size: i64,
) -> Result<(Vec<Payment>, i64), PortalError> {
    let date_from = date_from.map(str::to_owned);
    let date_to = date_to.map(str::to_owned);
    let status = status.map(str::to_owned);
    let search = search.map(str::to_owned);
    let connection = db::default_connection()?;
    let where_sql = "WHERE p.customer_id = $1
        AND ($2::text IS NULL OR CAST(p.payment_date AS date) >= CAST($2 AS date))
        AND ($3::text IS NULL OR CAST(p.payment_date AS date) <= CAST($3 AS date))
        AND ($4::text IS NULL OR p.status = $4)
        AND ($5::text IS NULL OR p.payment_number ILIKE '%' || $5 || '%' OR COALESCE(p.reference_number, '') ILIKE '%' || $5 || '%')";

    let count_sql = format!("SELECT COUNT(*) FROM payments p {where_sql}");
    let total: i64 = connection
        .query(AssertSqlSafe(count_sql))
        .bind(customer_id)
        .bind(date_from.clone())
        .bind(date_to.clone())
        .bind(status.clone())
        .bind(search.clone())
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    let order_by_sql = order_by_fragment(order_by, order_dir);
    let offset = page * size;
    let rows_sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM payments p LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
         {where_sql} ORDER BY {order_by_sql} LIMIT $6 OFFSET $7"
    );
    let rows: Vec<PaymentRow> = connection
        .query(AssertSqlSafe(rows_sql))
        .bind(customer_id)
        .bind(date_from)
        .bind(date_to)
        .bind(status)
        .bind(search)
        .bind(size)
        .bind(offset)
        .select_as()
        .await?;
    Ok((rows.into_iter().map(to_domain).collect(), total))
}

pub async fn list_all_payments(
    customer_id: Uuid,
    date_from: Option<&str>,
    date_to: Option<&str>,
    _payment_type: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<Payment>, PortalError> {
    let date_from = date_from.map(str::to_owned);
    let date_to = date_to.map(str::to_owned);
    let status = status.map(str::to_owned);
    let connection = db::default_connection()?;
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM payments p LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
         WHERE p.customer_id = $1
           AND ($2::text IS NULL OR CAST(p.payment_date AS date) >= CAST($2 AS date))
           AND ($3::text IS NULL OR CAST(p.payment_date AS date) <= CAST($3 AS date))
           AND ($4::text IS NULL OR p.status = $4)
         ORDER BY p.created_at DESC"
    );
    let rows: Vec<PaymentRow> = connection
        .query(AssertSqlSafe(sql))
        .bind(customer_id)
        .bind(date_from)
        .bind(date_to)
        .bind(status)
        .select_as()
        .await?;
    Ok(rows.into_iter().map(to_domain).collect())
}

pub async fn find_payment_by_id(id: Uuid) -> Result<Option<Payment>, PortalError> {
    let row: Option<PaymentRow> = db::query!(
        "SELECT p.id, p.payment_number, p.customer_id, p.amount, p.payment_method_id,
                pm.name AS payment_method_name, p.source, p.reference_number,
                to_char(p.payment_date, 'YYYY-MM-DD') AS payment_date,
                p.notes, p.status, p.applied_amount, p.created_by, p.created_by_name,
                to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                p.cancelled_reason, p.verified_by, p.verified_by_name,
                to_char(p.verified_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS verified_at,
                p.target_invoice_id, p.voucher_path
         FROM payments p
         LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
         WHERE p.id = {id}"
    )
    .select_one_as()
    .await?;
    Ok(row.map(to_domain))
}

pub async fn next_payment_number(year: i32, _payment_date: &str) -> Result<i32, PortalError> {
    let count: i64 = db::query!("SELECT COUNT(*) FROM payments WHERE EXTRACT(YEAR FROM payment_date) = {year}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    Ok((count + 1) as i32)
}

pub async fn insert_payment(payment: &Payment) -> Result<Payment, PortalError> {
    let id = payment.id;
    let payment_number = &payment.payment_number;
    let customer_id = payment.customer_id;
    let amount = &payment.amount;
    let payment_method_id = payment.payment_method_id;
    let source = &payment.source;
    let reference_number = payment.reference_number.as_deref();
    let payment_date = &payment.payment_date;
    let notes = payment.notes.as_deref();
    let status = &payment.status;
    let target_invoice_id = payment.target_invoice_id;
    let voucher_path = payment.voucher_path.as_deref();
    let applied_amount = &payment.applied_amount;
    let created_by = payment.created_by;
    let created_by_name = payment.created_by_name.as_deref();
    db::query!(
        "INSERT INTO payments (id, payment_number, customer_id, amount, payment_method_id, source,
            reference_number, payment_date, notes, status, target_invoice_id, voucher_path,
            applied_amount, created_by, created_by_name, created_at, updated_at)
         VALUES ({id}, {payment_number}, {customer_id}, {amount}, {payment_method_id}, {source},
            {reference_number}, CAST({payment_date} AS date), {notes}, {status}, {target_invoice_id}, {voucher_path},
            {applied_amount}, {created_by}, {created_by_name}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    match find_payment_by_id(id).await? {
        Some(saved) => Ok(saved),
        None => Err(PortalError::Infrastructure("Unable to create payment".into())),
    }
}

pub async fn list_pending_payments(customer_id: Uuid, invoice_id: Option<Uuid>) -> Result<Vec<Payment>, PortalError> {
    let connection = db::default_connection()?;
    let sql = format!(
        "SELECT {PAYMENT_COLUMNS} FROM payments p LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
         WHERE p.customer_id = $1 AND p.status = 'PENDING'
           AND ($2::uuid IS NULL OR p.target_invoice_id = $2 OR EXISTS (
                SELECT 1 FROM payment_targets pt WHERE pt.payment_id = p.id AND pt.invoice_id = $2
           ))
         ORDER BY p.created_at DESC"
    );
    let rows: Vec<PaymentRow> = connection
        .query(AssertSqlSafe(sql))
        .bind(customer_id)
        .bind(invoice_id)
        .select_as()
        .await?;
    Ok(rows.into_iter().map(to_domain).collect())
}

pub async fn unpaid_invoice_balances(customer_id: Uuid) -> Result<Vec<InvoiceBalance>, PortalError> {
    let rows: Vec<BalanceRow> = db::query!(
        "SELECT i.id AS invoice_id,
                to_char(i.issue_date, 'YYYY-MM-DD') AS issue_date,
                GREATEST(
                    i.subtotal - i.returned_total
                    - COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)
                    + COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)
                    - COALESCE((SELECT SUM(pa.allocated_amount) FROM payment_allocations pa WHERE pa.invoice_id = i.id), 0)
                    - (COALESCE((SELECT SUM(pt.amount) FROM payment_targets pt
                          JOIN payments p ON p.id = pt.payment_id
                          WHERE p.customer_id = i.customer_id AND p.status = 'PENDING' AND pt.invoice_id = i.id), 0)
                + COALESCE((SELECT SUM(p.amount) FROM payments p
                          WHERE p.customer_id = i.customer_id AND p.status = 'PENDING' AND p.target_invoice_id = i.id
                            AND NOT EXISTS (SELECT 1 FROM payment_targets ptx WHERE ptx.payment_id = p.id)), 0)),
                    0
                ) AS remaining_amount
         FROM invoices i
         WHERE i.customer_id = {customer_id}
           AND i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')
         ORDER BY i.issue_date ASC, i.created_at ASC"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .filter(|row| row.remaining_amount > laravel::numeric::Decimal::from(0))
        .map(|row| InvoiceBalance {
            invoice_id: row.invoice_id,
            issue_date: row.issue_date,
            remaining_amount: row.remaining_amount,
        })
        .collect())
}

pub async fn list_payment_methods() -> Result<Vec<PaymentMethod>, PortalError> {
    let rows: Vec<PaymentMethodRow> = db::query!(
        "SELECT id, code, name, description, is_active AS active,
                to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
         FROM payment_methods
         WHERE is_active = true
         ORDER BY name"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| PaymentMethod {
            id: row.id,
            code: row.code,
            name: row.name,
            description: row.description,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
        .collect())
}
