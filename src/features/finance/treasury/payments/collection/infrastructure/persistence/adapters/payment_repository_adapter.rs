use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

const SELECT_COLUMNS: &str = "id, payment_number, customer_id, amount, balance_amount, payment_method_id, source,
    reference_number, to_char(payment_date, 'YYYY-MM-DD') AS payment_date, notes, status,
    applied_amount, created_by, created_by_name,
    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
    cancelled_reason, verified_by, verified_by_name,
    to_char(verified_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS verified_at,
    target_invoice_id, voucher_path";

#[derive(Debug, db::FromRow)]
struct PaymentRow {
    id: Uuid,
    payment_number: String,
    customer_id: Uuid,
    amount: Decimal,
    balance_amount: Decimal,
    payment_method_id: Option<Uuid>,
    source: String,
    reference_number: Option<String>,
    payment_date: String,
    notes: Option<String>,
    status: String,
    applied_amount: Decimal,
    created_by: Option<Uuid>,
    created_by_name: Option<String>,
    created_at: String,
    updated_at: String,
    cancelled_reason: Option<String>,
    verified_by: Option<Uuid>,
    verified_by_name: Option<String>,
    verified_at: Option<String>,
    target_invoice_id: Option<Uuid>,
    voucher_path: Option<String>,
}

impl PaymentRow {
    fn into_domain(self) -> Payment {
        Payment::reconstitute(
            self.id,
            self.payment_number,
            self.customer_id,
            self.amount,
            self.balance_amount,
            self.payment_method_id,
            PaymentSource::parse(&self.source),
            self.reference_number,
            self.payment_date,
            self.notes,
            PaymentStatus::parse(&self.status).unwrap_or(PaymentStatus::Pending),
            self.applied_amount,
            self.created_by,
            self.created_by_name,
            self.created_at,
            self.updated_at,
            self.cancelled_reason,
            self.verified_by,
            self.verified_by_name,
            self.verified_at,
            self.target_invoice_id,
            self.voucher_path,
        )
    }
}

#[derive(Debug, Clone)]
pub struct InvoiceSnapshot {
    pub id: Uuid,
    pub customer_id: Uuid,
    pub number: String,
    pub total: Decimal,
}

#[derive(Clone, Default)]
pub struct PaymentRepositoryAdapter;

impl PaymentRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn has_pending_payment_for_customer(&self, customer_id: Uuid) -> FinanceResult<bool> {
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM payments WHERE customer_id = $1 AND status = 'PENDING'".to_string(),
            ))
            .bind(customer_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn save(&self, payment: &Payment) -> FinanceResult<Payment> {
        let sql = format!(
            "INSERT INTO payments (id, payment_number, customer_id, amount, balance_amount, payment_method_id, source,
                reference_number, payment_date, notes, status, applied_amount, created_by, created_by_name,
                created_at, updated_at, cancelled_reason, verified_by, verified_by_name, verified_at,
                target_invoice_id, voucher_path)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CAST($9 AS date), $10, $11, $12, $13, $14,
                CAST($15 AS timestamp), CAST($16 AS timestamp), $17, $18, $19,
                CAST($20 AS timestamp), $21, $22)
             ON CONFLICT (id) DO UPDATE SET payment_number = EXCLUDED.payment_number,
                customer_id = EXCLUDED.customer_id, amount = EXCLUDED.amount,
                balance_amount = EXCLUDED.balance_amount,
                payment_method_id = EXCLUDED.payment_method_id, source = EXCLUDED.source,
                reference_number = EXCLUDED.reference_number, payment_date = EXCLUDED.payment_date,
                notes = EXCLUDED.notes, status = EXCLUDED.status, applied_amount = EXCLUDED.applied_amount,
                updated_at = EXCLUDED.updated_at, cancelled_reason = EXCLUDED.cancelled_reason,
                verified_by = EXCLUDED.verified_by, verified_by_name = EXCLUDED.verified_by_name,
                verified_at = EXCLUDED.verified_at, target_invoice_id = EXCLUDED.target_invoice_id,
                voucher_path = EXCLUDED.voucher_path
             RETURNING {SELECT_COLUMNS}"
        );
        let row: Option<PaymentRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(payment.id)
            .bind(payment.payment_number.clone())
            .bind(payment.customer_id)
            .bind(payment.amount.clone())
            .bind(payment.balance_amount.clone())
            .bind(payment.payment_method_id)
            .bind(payment.source.as_str())
            .bind(payment.reference_number.clone())
            .bind(payment.payment_date.clone())
            .bind(payment.notes.clone())
            .bind(payment.status.as_str())
            .bind(payment.applied_amount.clone())
            .bind(payment.created_by)
            .bind(payment.created_by_name.clone())
            .bind(payment.created_at.clone())
            .bind(payment.updated_at.clone())
            .bind(payment.cancelled_reason.clone())
            .bind(payment.verified_by)
            .bind(payment.verified_by_name.clone())
            .bind(payment.verified_at.clone())
            .bind(payment.target_invoice_id)
            .bind(payment.voucher_path.clone())
            .insert_returning_as()
            .await?;
        row.map(PaymentRow::into_domain)
            .ok_or_else(|| FinanceError::Infrastructure("Unable to save payment".into()))
    }

    pub async fn insert_many(&self, payments: &[Payment]) -> FinanceResult<()> {
        if payments.is_empty() {
            return Ok(());
        }
        const COLUMNS: usize = 22;
        let mut sql = String::from(
            "INSERT INTO payments (id, payment_number, customer_id, amount, balance_amount, payment_method_id, source,
                reference_number, payment_date, notes, status, applied_amount, created_by, created_by_name,
                created_at, updated_at, cancelled_reason, verified_by, verified_by_name, verified_at,
                target_invoice_id, voucher_path) VALUES ",
        );
        for index in 0..payments.len() {
            if index > 0 {
                sql.push_str(", ");
            }
            let base = index * COLUMNS + 1;
            sql.push_str(&format!(
                "(${0}, ${1}, ${2}, ${3}, ${4}, ${5}, ${6}, ${7}, CAST(${8} AS date), ${9}, ${10}, ${11}, ${12}, ${13}, CAST(${14} AS timestamp), CAST(${15} AS timestamp), ${16}, ${17}, ${18}, CAST(${19} AS timestamp), ${20}, ${21})",
                base,
                base + 1,
                base + 2,
                base + 3,
                base + 4,
                base + 5,
                base + 6,
                base + 7,
                base + 8,
                base + 9,
                base + 10,
                base + 11,
                base + 12,
                base + 13,
                base + 14,
                base + 15,
                base + 16,
                base + 17,
                base + 18,
                base + 19,
                base + 20,
                base + 21,
            ));
        }
        let mut query = db::default_connection()?.query(AssertSqlSafe(sql));
        for payment in payments {
            query = query
                .bind(payment.id)
                .bind(payment.payment_number.clone())
                .bind(payment.customer_id)
                .bind(payment.amount.clone())
                .bind(payment.balance_amount.clone())
                .bind(payment.payment_method_id)
                .bind(payment.source.as_str())
                .bind(payment.reference_number.clone())
                .bind(payment.payment_date.clone())
                .bind(payment.notes.clone())
                .bind(payment.status.as_str())
                .bind(payment.applied_amount.clone())
                .bind(payment.created_by)
                .bind(payment.created_by_name.clone())
                .bind(payment.created_at.clone())
                .bind(payment.updated_at.clone())
                .bind(payment.cancelled_reason.clone())
                .bind(payment.verified_by)
                .bind(payment.verified_by_name.clone())
                .bind(payment.verified_at.clone())
                .bind(payment.target_invoice_id)
                .bind(payment.voucher_path.clone());
        }
        query.insert().await?;
        Ok(())
    }

    pub async fn planning_context(&self) -> FinanceResult<(i32, i32, String)> {
        #[derive(Debug, db::FromRow)]
        struct PlanningContextRow {
            year: i32,
            next_sequence: i32,
            now: String,
        }
        let row: Option<PlanningContextRow> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int AS year,
                    COALESCE((SELECT MAX(CAST(SPLIT_PART(payment_number, '-', 3) AS BIGINT))
                        FROM payments
                        WHERE payment_number LIKE 'PAY-' || EXTRACT(YEAR FROM CURRENT_DATE)::int || '-%'), 0)::int + 1 AS next_sequence,
                    to_char(CURRENT_TIMESTAMP, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS now"
                    .to_string(),
            ))
            .select_one_as()
            .await?;
        let row = row.ok_or_else(|| FinanceError::Infrastructure("Unable to read planning context".into()))?;
        Ok((row.year, row.next_sequence, row.now))
    }

    pub async fn find_by_id(&self, id: Uuid) -> FinanceResult<Option<Payment>> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM payments WHERE id = $1");
        let row: Option<PaymentRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(id)
            .select_one_as()
            .await?;
        Ok(row.map(PaymentRow::into_domain))
    }

    pub async fn delete_by_id(&self, id: Uuid) -> FinanceResult<()> {
        db::default_connection()?
            .query(AssertSqlSafe("DELETE FROM payments WHERE id = $1".to_string()))
            .bind(id)
            .delete()
            .await?;
        Ok(())
    }

    pub async fn count_by_payment_method(&self, id: Uuid) -> FinanceResult<i64> {
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM payments WHERE payment_method_id = $1".to_string(),
            ))
            .bind(id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count)
    }

    pub async fn get_refundable_amount(&self, customer_id: Uuid) -> FinanceResult<Decimal> {
        let value: Option<Decimal> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COALESCE(SUM(amount), 0) FROM payments WHERE customer_id = $1 AND status = 'APPLIED'"
                    .to_string(),
            ))
            .bind(customer_id)
            .scalar::<Decimal>()
            .await?;
        Ok(value.unwrap_or_else(|| Decimal::from(0)))
    }

    pub async fn get_next_sequence_for_year(&self, year: i32) -> FinanceResult<i32> {
        let max_sequence: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COALESCE(MAX(CAST(SPLIT_PART(payment_number, '-', 3) AS BIGINT)), 0)
                 FROM payments WHERE payment_number LIKE $1"
                    .to_string(),
            ))
            .bind(format!("PAY-{year}-%"))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(max_sequence as i32 + 1)
    }

    pub async fn customer_exists(&self, customer_id: Uuid) -> FinanceResult<bool> {
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM customers WHERE id = $1".to_string(),
            ))
            .bind(customer_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn customer_balance(&self, customer_id: Uuid) -> FinanceResult<Option<Decimal>> {
        db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT total_balance FROM customer_balances WHERE customer_id = $1".to_string(),
            ))
            .bind(customer_id)
            .scalar::<Decimal>()
            .await
            .map_err(FinanceError::from)
    }

    pub async fn find_actor_name(&self, user_id: Uuid) -> FinanceResult<Option<String>> {
        db::default_connection()?
            .query(AssertSqlSafe("SELECT user_name FROM users WHERE id = $1".to_string()))
            .bind(user_id)
            .scalar::<String>()
            .await
            .map_err(FinanceError::from)
    }

    pub async fn find_page_with_filters(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<Uuid>,
        status: Option<String>,
        search: Option<String>,
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
    ) -> FinanceResult<(Vec<Payment>, i64)> {
        let pattern = match search {
            Some(value) if !value.trim().is_empty() => format!("%{}%", value.trim().to_lowercase()),
            _ => String::new(),
        };
        let where_sql = "WHERE ($1::date IS NULL OR payment_date >= $1::date)
            AND ($2::date IS NULL OR payment_date <= $2::date)
            AND ($3::uuid IS NULL OR customer_id = $3)
            AND ($4::text IS NULL OR status = $4)
            AND ($5::text IS NULL OR $5 = '' OR payment_number ILIKE $5 OR COALESCE(reference_number, '') ILIKE $5)";
        let search_order = if pattern.is_empty() {
            ""
        } else {
            "CASE WHEN payment_number ILIKE substring($5::text from 2) OR COALESCE(reference_number, '') ILIKE substring($5::text from 2) THEN 0 ELSE 1 END, "
        };
        let order = match order_by.as_deref().unwrap_or("createdAt") {
            "paymentNumber" => "payment_number",
            "amount" => "amount",
            "status" => "status",
            "paymentDate" => "payment_date",
            _ => "created_at",
        };
        let direction = if order_dir
            .as_deref()
            .is_some_and(|value| value.eq_ignore_ascii_case("desc"))
        {
            "DESC"
        } else {
            "ASC"
        };
        let connection = db::default_connection()?;
        let total: i64 = connection
            .query(AssertSqlSafe(format!("SELECT COUNT(*) FROM payments {where_sql}")))
            .bind(date_from.clone())
            .bind(date_to.clone())
            .bind(customer_id)
            .bind(status.clone())
            .bind(pattern.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows_sql = format!(
            "SELECT {SELECT_COLUMNS} FROM payments {where_sql}
             ORDER BY {search_order}{order} {direction}, id {direction} LIMIT $6 OFFSET $7"
        );
        let rows: Vec<PaymentRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(date_from)
            .bind(date_to)
            .bind(customer_id)
            .bind(status)
            .bind(pattern)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        Ok((rows.into_iter().map(PaymentRow::into_domain).collect(), total))
    }

    pub async fn invoice_snapshot(&self, invoice_id: Uuid) -> FinanceResult<Option<InvoiceSnapshot>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            customer_id: Uuid,
            invoice_number: String,
            total: Decimal,
        }
        let row: Option<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT i.id, i.customer_id, i.invoice_number,
                    (i.subtotal - COALESCE(i.returned_total, 0)
                     - COALESCE((SELECT SUM(amount) FROM credit_notes WHERE invoice_id = i.id), 0)
                     + COALESCE((SELECT SUM(amount) FROM debit_notes WHERE invoice_id = i.id), 0)) AS total
                 FROM invoices i WHERE i.id = $1"
                    .to_string(),
            ))
            .bind(invoice_id)
            .select_one_as()
            .await?;
        Ok(row.map(|row| InvoiceSnapshot {
            id: row.id,
            customer_id: row.customer_id,
            number: row.invoice_number,
            total: row.total,
        }))
    }

    pub async fn invoice_available_amount(&self, invoice_id: Uuid) -> FinanceResult<Option<Decimal>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            available: Decimal,
        }
        let row: Option<Row> = db::query!(
            "SELECT GREATEST(
                i.subtotal - COALESCE(i.returned_total, 0)
                - COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)
                + COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)
                - COALESCE((SELECT SUM(pa.allocated_amount) FROM payment_allocations pa
                    JOIN payments p ON p.id = pa.payment_id AND p.status NOT IN ('CANCELLED', 'REJECTED')
                    WHERE pa.invoice_id = i.id), 0)
                - COALESCE((SELECT SUM(pt.amount) FROM payment_targets pt
                    JOIN payments p ON p.id = pt.payment_id AND p.status = 'PENDING'
                    WHERE pt.invoice_id = i.id), 0)
                - COALESCE((SELECT SUM(p.amount) FROM payments p
                    WHERE p.status = 'PENDING' AND p.target_invoice_id = i.id
                      AND NOT EXISTS (SELECT 1 FROM payment_targets pt WHERE pt.payment_id = p.id)), 0),
                0
            ) AS available
            FROM invoices i WHERE i.id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| row.available))
    }

    pub async fn find_unpaid_with_allocated_by_customer_id(
        &self,
        customer_id: Uuid,
    ) -> FinanceResult<Vec<(InvoiceSnapshot, Decimal)>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            customer_id: Uuid,
            invoice_number: String,
            total: Decimal,
            allocated: Decimal,
        }
        let rows: Vec<Row> = db::query!(
            "WITH customer_invoices AS (
                SELECT i.id, i.customer_id, i.invoice_number, i.subtotal, i.returned_total, i.created_at
                FROM invoices i
                WHERE i.customer_id = {customer_id}
                  AND i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')
            ), credits AS (
                SELECT cn.invoice_id, SUM(cn.amount) AS total
                FROM credit_notes cn
                JOIN customer_invoices ci ON ci.id = cn.invoice_id
                GROUP BY cn.invoice_id
            ), debits AS (
                SELECT dn.invoice_id, SUM(dn.amount) AS total
                FROM debit_notes dn
                JOIN customer_invoices ci ON ci.id = dn.invoice_id
                GROUP BY dn.invoice_id
            ), allocations AS (
                SELECT x.invoice_id, SUM(x.amount) AS total
                FROM (
                    SELECT pa.invoice_id, pa.allocated_amount AS amount
                    FROM payment_allocations pa
                    JOIN payments p ON p.id = pa.payment_id AND p.status NOT IN ('CANCELLED', 'REJECTED')
                    JOIN customer_invoices ci ON ci.id = pa.invoice_id
                    UNION ALL
                    SELECT pt.invoice_id, pt.amount
                    FROM payment_targets pt
                    JOIN payments p ON p.id = pt.payment_id AND p.status = 'PENDING'
                    JOIN customer_invoices ci ON ci.id = pt.invoice_id
                    UNION ALL
                    SELECT p.target_invoice_id AS invoice_id, p.amount
                    FROM payments p
                    JOIN customer_invoices ci ON ci.id = p.target_invoice_id
                    WHERE p.status = 'PENDING'
                      AND p.target_invoice_id IS NOT NULL
                      AND NOT EXISTS (SELECT 1 FROM payment_targets pt WHERE pt.payment_id = p.id)
                ) x
                GROUP BY x.invoice_id
            )
            SELECT ci.id, ci.customer_id, ci.invoice_number,
                (ci.subtotal - COALESCE(ci.returned_total, 0) - COALESCE(cr.total, 0) + COALESCE(db.total, 0)) AS total,
                COALESCE(al.total, 0) AS allocated
            FROM customer_invoices ci
            LEFT JOIN credits cr ON cr.invoice_id = ci.id
            LEFT JOIN debits db ON db.invoice_id = ci.id
            LEFT JOIN allocations al ON al.invoice_id = ci.id
            ORDER BY ci.created_at DESC"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                (
                    InvoiceSnapshot {
                        id: row.id,
                        customer_id: row.customer_id,
                        number: row.invoice_number,
                        total: row.total,
                    },
                    row.allocated,
                )
            })
            .collect())
    }

    pub async fn recalculate_status(&self, invoice_id: Uuid) -> FinanceResult<()> {
        #[derive(Debug, db::FromRow)]
        struct InvoiceRow {
            status: String,
            subtotal: Decimal,
            returned_total: Option<Decimal>,
            credit: Decimal,
            debit: Decimal,
            paid: Decimal,
        }
        let row: Option<InvoiceRow> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT i.status, i.subtotal, i.returned_total,
                    COALESCE((SELECT SUM(amount) FROM credit_notes WHERE invoice_id = i.id), 0) AS credit,
                    COALESCE((SELECT SUM(amount) FROM debit_notes WHERE invoice_id = i.id), 0) AS debit,
                    COALESCE((SELECT SUM(a.allocated_amount) FROM payment_allocations a
                        JOIN payments p ON p.id = a.payment_id
                        WHERE a.invoice_id = i.id AND p.status NOT IN ('CANCELLED', 'REJECTED')), 0) AS paid
                 FROM invoices i WHERE i.id = $1"
                    .to_string(),
            ))
            .bind(invoice_id)
            .select_one_as()
            .await?;
        let Some(row) = row else {
            return Err(FinanceError::NotFound(format!("Invoice not found: {invoice_id}")));
        };
        if matches!(row.status.as_str(), "DRAFT" | "CANCELLED" | "FULLY_RETURNED") {
            return Ok(());
        }
        let effective_total =
            row.subtotal - row.returned_total.unwrap_or_else(|| Decimal::from(0)) - row.credit + row.debit;
        let balance = effective_total.clone() - row.paid;
        let new_status = if balance <= Decimal::from(0) {
            "PAID"
        } else if balance < effective_total {
            "PARTIALLY_PAID"
        } else {
            "PENDING_PAYMENT"
        };
        db::default_connection()?
            .query(AssertSqlSafe(
                "UPDATE invoices SET status = $2, updated_at = CURRENT_TIMESTAMP WHERE id = $1".to_string(),
            ))
            .bind(invoice_id)
            .bind(new_status.to_owned())
            .update()
            .await?;
        Ok(())
    }

    pub async fn recalculate_statuses(&self, invoice_ids: &[Uuid]) -> FinanceResult<()> {
        if invoice_ids.is_empty() {
            return Ok(());
        }
        let ids = invoice_ids.to_vec();
        db::query!(
            "UPDATE invoices i
             SET status = CASE
                    WHEN (i.subtotal - COALESCE(i.returned_total, 0)
                        - COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)
                        + COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)
                        - COALESCE((SELECT SUM(a.allocated_amount) FROM payment_allocations a
                            JOIN payments p ON p.id = a.payment_id
                            WHERE a.invoice_id = i.id AND p.status NOT IN ('CANCELLED', 'REJECTED')), 0)) <= 0 THEN 'PAID'
                    WHEN COALESCE((SELECT SUM(a.allocated_amount) FROM payment_allocations a
                            JOIN payments p ON p.id = a.payment_id
                            WHERE a.invoice_id = i.id AND p.status NOT IN ('CANCELLED', 'REJECTED')), 0) > 0 THEN 'PARTIALLY_PAID'
                    ELSE 'PENDING_PAYMENT'
                 END,
                 updated_at = CURRENT_TIMESTAMP
             WHERE i.id IN ({...ids})
               AND i.status NOT IN ('DRAFT', 'CANCELLED', 'FULLY_RETURNED')"
        )
        .update()
        .await?;
        Ok(())
    }

    pub async fn update_statuses(&self, invoice_ids: &[Uuid], status: &str) -> FinanceResult<()> {
        if invoice_ids.is_empty() {
            return Ok(());
        }
        let status = status.to_owned();
        let ids = invoice_ids.to_vec();
        db::query!("UPDATE invoices SET status = {status}, updated_at = CURRENT_TIMESTAMP WHERE id IN ({...ids})")
            .update()
            .await?;
        Ok(())
    }

    pub async fn find_splits(&self, payment_id: Uuid) -> FinanceResult<Vec<crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentSplitView>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            payment_method_id: Option<Uuid>,
            payment_method_name: Option<String>,
            source: String,
            amount: Decimal,
            reference_number: Option<String>,
            voucher_path: Option<String>,
        }
        let rows: Vec<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT ps.id, ps.payment_method_id, pm.name AS payment_method_name, ps.source,
                    ps.amount, ps.reference_number, ps.voucher_path
                 FROM payment_splits ps
                 LEFT JOIN payment_methods pm ON pm.id = ps.payment_method_id
                 WHERE ps.payment_id = $1
                 ORDER BY ps.position ASC, ps.created_at ASC, ps.id ASC"
                    .to_string(),
            ))
            .bind(payment_id)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentSplitView {
                id: row.id,
                payment_method_id: row.payment_method_id,
                payment_method_name: row.payment_method_name,
                source: row.source,
                amount: row.amount,
                reference_number: row.reference_number,
                voucher_path: row.voucher_path,
            })
            .collect())
    }

    pub async fn order_id_for_payment(&self, payment_id: Uuid) -> FinanceResult<Option<Uuid>> {
        let value: Option<Option<Uuid>> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT target_order_id FROM payments WHERE id = $1".to_string(),
            ))
            .bind(payment_id)
            .scalar::<Option<Uuid>>()
            .await?;
        Ok(value.flatten())
    }

    pub async fn consume_customer_balance(
        &self,
        customer_id: Uuid,
        amount: Decimal,
        invoice_id: Option<Uuid>,
        number: Option<String>,
        actor_id: Option<Uuid>,
    ) -> FinanceResult<()> {
        if amount <= Decimal::from(0) {
            return Err(FinanceError::Validation("Amount must be greater than zero".into()));
        }
        #[derive(Debug, db::FromRow)]
        struct BalanceConsumeRow {
            current_balance: Option<Decimal>,
            transaction_id: Option<Uuid>,
        }
        let tx_id = Uuid::new_v4();
        let negative_amount = -amount.clone();
        let result: Option<BalanceConsumeRow> = db::default_connection()?
            .query(AssertSqlSafe(
                "WITH target AS (
                    SELECT id, total_balance FROM customer_balances WHERE customer_id = $1
                ), updated AS (
                    UPDATE customer_balances cb
                    SET total_balance = cb.total_balance - $2, updated_at = CURRENT_TIMESTAMP
                    FROM target t
                    WHERE cb.id = t.id AND t.total_balance >= $2
                    RETURNING cb.id
                ), inserted AS (
                    INSERT INTO balance_transactions (id, customer_id, type, amount, reference_type, reference_id,
                        number, reference_number, created_by, created_at)
                    SELECT $3, $1, 'INVOICES', $4, 'INVOICES', $5, $6, NULL, $7, CURRENT_TIMESTAMP
                    FROM updated
                    RETURNING id
                )
                SELECT (SELECT total_balance FROM target) AS current_balance,
                       (SELECT id FROM inserted) AS transaction_id"
                    .to_string(),
            ))
            .bind(customer_id)
            .bind(amount.clone())
            .bind(tx_id)
            .bind(negative_amount)
            .bind(invoice_id)
            .bind(number)
            .bind(actor_id)
            .select_one_as()
            .await?;
        let result = result.ok_or_else(|| FinanceError::Infrastructure("Unable to consume balance".into()))?;
        if result.current_balance.is_none() {
            return Err(FinanceError::Validation(format!(
                "Customer balance not found for customer id: {customer_id}"
            )));
        }
        if result.transaction_id.is_none() {
            return Err(FinanceError::Validation("Amount exceeds current balance".into()));
        }
        Ok(())
    }
}
