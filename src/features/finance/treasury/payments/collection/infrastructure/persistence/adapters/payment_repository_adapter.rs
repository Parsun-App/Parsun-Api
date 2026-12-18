use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use crate::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

const SELECT_COLUMNS: &str = "id, payment_number, customer_id, amount, payment_method_id, source,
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

    pub async fn save(&self, payment: &Payment) -> FinanceResult<Payment> {
        let sql = format!(
            "INSERT INTO payments (id, payment_number, customer_id, amount, payment_method_id, source,
                reference_number, payment_date, notes, status, applied_amount, created_by, created_by_name,
                created_at, updated_at, cancelled_reason, verified_by, verified_by_name, verified_at,
                target_invoice_id, voucher_path)
             VALUES ($1, $2, $3, $4, $5, $6, $7, CAST($8 AS date), $9, $10, $11, $12, $13,
                CAST($14 AS timestamp), CAST($15 AS timestamp), $16, $17, $18,
                CAST($19 AS timestamp), $20, $21)
             ON CONFLICT (id) DO UPDATE SET payment_number = EXCLUDED.payment_number,
                customer_id = EXCLUDED.customer_id, amount = EXCLUDED.amount,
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
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM payments WHERE payment_date BETWEEN CAST($1 AS date) AND CAST($2 AS date)"
                    .to_string(),
            ))
            .bind(format!("{year}-01-01"))
            .bind(format!("{year}-12-31"))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count as i32 + 1)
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
             ORDER BY {order} {direction}, id {direction} LIMIT $6 OFFSET $7"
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

    pub async fn find_unpaid_by_customer_id(&self, customer_id: Uuid) -> FinanceResult<Vec<InvoiceSnapshot>> {
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            customer_id: Uuid,
            invoice_number: String,
            total: Decimal,
        }
        let rows: Vec<Row> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT i.id, i.customer_id, i.invoice_number,
                    (i.subtotal - COALESCE(i.returned_total, 0)
                     - COALESCE((SELECT SUM(amount) FROM credit_notes WHERE invoice_id = i.id), 0)
                     + COALESCE((SELECT SUM(amount) FROM debit_notes WHERE invoice_id = i.id), 0)) AS total
                 FROM invoices i
                 WHERE i.customer_id = $1 AND i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')
                 ORDER BY i.created_at DESC"
                    .to_string(),
            ))
            .bind(customer_id)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| InvoiceSnapshot {
                id: row.id,
                customer_id: row.customer_id,
                number: row.invoice_number,
                total: row.total,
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
                        WHERE a.invoice_id = i.id AND p.status <> 'CANCELLED'), 0) AS paid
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

    pub async fn update_statuses(&self, invoice_ids: &[Uuid], status: &str) -> FinanceResult<()> {
        for id in invoice_ids {
            db::default_connection()?
                .query(AssertSqlSafe(
                    "UPDATE invoices SET status = $2, updated_at = CURRENT_TIMESTAMP WHERE id = $1".to_string(),
                ))
                .bind(*id)
                .bind(status.to_owned())
                .update()
                .await?;
        }
        Ok(())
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
        let connection = db::default_connection()?;
        let balance_id: Option<Uuid> = connection
            .query(AssertSqlSafe(
                "SELECT id FROM customer_balances WHERE customer_id = $1".to_string(),
            ))
            .bind(customer_id)
            .scalar::<Uuid>()
            .await?;
        let Some(balance_id) = balance_id else {
            return Err(FinanceError::Validation(format!(
                "Customer balance not found for customer id: {customer_id}"
            )));
        };
        let total: Decimal = connection
            .query(AssertSqlSafe(
                "SELECT total_balance FROM customer_balances WHERE id = $1".to_string(),
            ))
            .bind(balance_id)
            .scalar::<Decimal>()
            .await?
            .unwrap_or_else(|| Decimal::from(0));
        if amount > total {
            return Err(FinanceError::Validation("Amount exceeds current balance".into()));
        }
        connection
            .query(AssertSqlSafe(
                "UPDATE customer_balances SET total_balance = total_balance - $2, updated_at = CURRENT_TIMESTAMP WHERE id = $1".to_string(),
            ))
            .bind(balance_id)
            .bind(amount.clone())
            .update()
            .await?;
        let tx_id = Uuid::new_v4();
        connection
            .query(AssertSqlSafe(
                "INSERT INTO balance_transactions (id, customer_id, type, amount, reference_type, reference_id,
                    number, reference_number, created_by, created_at)
                 VALUES ($1, $2, 'INVOICES', $3, 'INVOICES', $4, $5, NULL, $6, CURRENT_TIMESTAMP)"
                    .to_string(),
            ))
            .bind(tx_id)
            .bind(customer_id)
            .bind(-amount)
            .bind(invoice_id)
            .bind(number)
            .bind(actor_id)
            .insert()
            .await?;
        Ok(())
    }
}
