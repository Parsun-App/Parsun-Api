use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment::SupplierPayment;
use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_source::SupplierPaymentSource;
use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_status::SupplierPaymentStatus;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

const SELECT_COLUMNS: &str = "id, payment_number, supplier_id, amount, payment_method_id, source,
    reference_number, to_char(payment_date, 'YYYY-MM-DD') AS payment_date, notes, status,
    applied_amount, created_by, created_by_name,
    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
    cancelled_reason, verified_by, verified_by_name,
    to_char(verified_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS verified_at, voucher_path";

#[derive(Debug, db::FromRow)]
struct SupplierPaymentRow {
    id: Uuid,
    payment_number: String,
    supplier_id: Uuid,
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
    voucher_path: Option<String>,
}

impl SupplierPaymentRow {
    fn into_domain(self) -> SupplierPayment {
        SupplierPayment::reconstitute(
            self.id,
            self.payment_number,
            self.supplier_id,
            self.amount,
            self.payment_method_id,
            SupplierPaymentSource::parse(&self.source),
            self.reference_number,
            self.payment_date,
            self.notes,
            SupplierPaymentStatus::parse(&self.status).unwrap_or(SupplierPaymentStatus::Pending),
            self.applied_amount,
            self.created_by,
            self.created_by_name,
            self.created_at,
            self.updated_at,
            self.cancelled_reason,
            self.verified_by,
            self.verified_by_name,
            self.verified_at,
            self.voucher_path,
        )
    }
}

#[derive(Clone, Default)]
pub struct SupplierPaymentRepositoryAdapter;

impl SupplierPaymentRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn save(&self, payment: &SupplierPayment) -> FinanceResult<SupplierPayment> {
        let sql = format!(
            "INSERT INTO supplier_payments (id, payment_number, supplier_id, amount, payment_method_id, source,
                reference_number, payment_date, notes, status, applied_amount, created_by, created_by_name,
                created_at, updated_at, cancelled_reason, verified_by, verified_by_name, verified_at, voucher_path)
             VALUES ($1, $2, $3, $4, $5, $6, $7, CAST($8 AS date), $9, $10, $11, $12, $13,
                CAST($14 AS timestamp), CAST($15 AS timestamp), $16, $17, $18, CAST($19 AS timestamp), $20)
             ON CONFLICT (id) DO UPDATE SET payment_number = EXCLUDED.payment_number,
                supplier_id = EXCLUDED.supplier_id, amount = EXCLUDED.amount,
                payment_method_id = EXCLUDED.payment_method_id, source = EXCLUDED.source,
                reference_number = EXCLUDED.reference_number, payment_date = EXCLUDED.payment_date,
                notes = EXCLUDED.notes, status = EXCLUDED.status, applied_amount = EXCLUDED.applied_amount,
                updated_at = EXCLUDED.updated_at, cancelled_reason = EXCLUDED.cancelled_reason,
                verified_by = EXCLUDED.verified_by, verified_by_name = EXCLUDED.verified_by_name,
                verified_at = EXCLUDED.verified_at, voucher_path = EXCLUDED.voucher_path
             RETURNING {SELECT_COLUMNS}"
        );
        let row: Option<SupplierPaymentRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(payment.id)
            .bind(payment.payment_number.clone())
            .bind(payment.supplier_id)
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
            .bind(payment.voucher_path.clone())
            .insert_returning_as()
            .await?;
        row.map(SupplierPaymentRow::into_domain)
            .ok_or_else(|| FinanceError::Infrastructure("Unable to save supplier payment".into()))
    }

    pub async fn has_pending_payment_for_supplier(&self, supplier_id: Uuid) -> FinanceResult<bool> {
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM supplier_payments WHERE supplier_id = $1 AND status = 'PENDING'"
                    .to_string(),
            ))
            .bind(supplier_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn supplier_exists(&self, supplier_id: Uuid) -> FinanceResult<bool> {
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM suppliers WHERE id = $1".to_string(),
            ))
            .bind(supplier_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn find_by_id(&self, id: Uuid) -> FinanceResult<Option<SupplierPayment>> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM supplier_payments WHERE id = $1");
        let row: Option<SupplierPaymentRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(id)
            .select_one_as()
            .await?;
        Ok(row.map(SupplierPaymentRow::into_domain))
    }

    pub async fn delete_by_id(&self, id: Uuid) -> FinanceResult<()> {
        db::default_connection()?
            .query(AssertSqlSafe("DELETE FROM supplier_payments WHERE id = $1".to_string()))
            .bind(id)
            .delete()
            .await?;
        Ok(())
    }

    pub async fn get_next_sequence_for_year(&self, year: i32) -> FinanceResult<i32> {
        let max_sequence: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COALESCE(MAX(CAST(SPLIT_PART(payment_number, '-', 3) AS BIGINT)), 0)
                 FROM supplier_payments WHERE payment_number LIKE $1"
                    .to_string(),
            ))
            .bind(format!("SPAY-{year}-%"))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(max_sequence as i32 + 1)
    }

    pub async fn find_page_with_filters(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        supplier_id: Option<Uuid>,
        status: Option<String>,
        search: Option<String>,
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
    ) -> FinanceResult<(Vec<SupplierPayment>, i64)> {
        let pattern = match search {
            Some(value) if !value.trim().is_empty() => format!("%{}%", value.trim().to_lowercase()),
            _ => String::new(),
        };
        let where_sql = "WHERE ($1::date IS NULL OR payment_date >= $1::date)
            AND ($2::date IS NULL OR payment_date <= $2::date)
            AND ($3::uuid IS NULL OR supplier_id = $3)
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
            .query(AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM supplier_payments {where_sql}"
            )))
            .bind(date_from.clone())
            .bind(date_to.clone())
            .bind(supplier_id)
            .bind(status.clone())
            .bind(pattern.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows_sql = format!(
            "SELECT {SELECT_COLUMNS} FROM supplier_payments {where_sql}
             ORDER BY {search_order}{order} {direction}, id {direction} LIMIT $6 OFFSET $7"
        );
        let rows: Vec<SupplierPaymentRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(date_from)
            .bind(date_to)
            .bind(supplier_id)
            .bind(status)
            .bind(pattern)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        Ok((rows.into_iter().map(SupplierPaymentRow::into_domain).collect(), total))
    }
}
