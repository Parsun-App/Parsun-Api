use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payables::application::customer_debt::use_case::supplier_debt_action::SupplierDebtAction;
use crate::features::finance::treasury::payables::application::dto::response::payable_payment_history_response::PayablePaymentHistoryResponse;
use crate::features::finance::treasury::payables::application::dto::response::payables_summary_response::PayablesSummaryResponse;
use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_list_response::SupplierDebtListResponse;
use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_summary_response::SupplierDebtSummaryResponse;
use crate::features::finance::treasury::payables::application::dto::response::supplier_purchase_debt_response::SupplierPurchaseDebtResponse;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::shared::utils::current_timestamp;
use crate::shared::dto::PageResponse;

const DEBT_SUBQUERY: &str = "SELECT p.supplier_id AS supplier_id,
    COUNT(*) AS purchase_count,
    SUM(p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0)) AS total_debt,
    MIN(p.due_date) AS oldest_due
    FROM purchases p
    LEFT JOIN (
        SELECT purchase_id, SUM(allocated_amount) AS paid
        FROM supplier_payment_allocations
        GROUP BY purchase_id
    ) pa ON pa.purchase_id = p.id
    WHERE p.status NOT IN ('DRAFT', 'MANUFACTURING', 'SENT', 'RECEIVING', 'CANCELLED', 'PAID', 'FULLY_RETURNED')
    GROUP BY p.supplier_id
    HAVING SUM(p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0)) > 0";

fn safe_date_filter(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (trimmed.len() == 10 && trimmed.chars().all(|c| c.is_ascii_digit() || c == '-'))
        .then(|| trimmed.to_string())
}

fn supplier_purchase_filter_conditions(
    statuses: Option<&[String]>,
    payment_type: Option<&str>,
    due_status: Option<&str>,
    return_status: Option<&[String]>,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Vec<String> {
    let mut conditions = Vec::new();
    let status_conditions = supplier_purchase_status_conditions(statuses);
    if !status_conditions.is_empty() {
        conditions.push(format!("({})", status_conditions.join(" OR ")));
    }
    if let Some(payment_type) = payment_type.filter(|value| !value.trim().is_empty()) {
        let normalized = payment_type.trim().to_uppercase();
        if matches!(normalized.as_str(), "CASH" | "CREDIT") {
            conditions.push(format!("LOWER(p.payment_type) = LOWER('{normalized}')"));
        }
    }
    if let Some(due_status) = due_status.filter(|value| !value.trim().is_empty()) {
        match due_status.trim().to_uppercase().as_str() {
            "OVERDUE" => conditions.push(
                "p.due_date < CURRENT_DATE AND p.status IN ('CONFIRMED', 'PARTIALLY_PAID', 'OVERDUE')"
                    .to_string(),
            ),
            "CURRENT" => conditions.push(
                "(p.due_date IS NULL OR p.due_date >= CURRENT_DATE) AND p.status IN ('CONFIRMED', 'PARTIALLY_PAID', 'OVERDUE')"
                    .to_string(),
            ),
            _ => {}
        }
    }
    let return_values: Vec<String> = return_status
        .unwrap_or(&[])
        .iter()
        .filter_map(|value| match value.trim().to_uppercase().as_str() {
            "NONE" => Some("none"),
            "PARTIAL" => Some("partial_return"),
            "FULL" => Some("fully_returned"),
            _ => None,
        })
        .map(str::to_string)
        .collect();
    if !return_values.is_empty() {
        let list = return_values
            .iter()
            .map(|value| format!("'{value}'"))
            .collect::<Vec<_>>()
            .join(", ");
        conditions.push(format!(
            "LOWER(COALESCE(p.return_status, 'NONE')) IN ({list})"
        ));
    }
    if let Some(date_from) = safe_date_filter(date_from) {
        conditions.push(format!("p.created_at >= '{date_from}'::date"));
    }
    if let Some(date_to) = safe_date_filter(date_to) {
        conditions.push(format!(
            "p.created_at < ('{date_to}'::date + INTERVAL '1 day')"
        ));
    }
    conditions
}

fn supplier_purchase_status_conditions(statuses: Option<&[String]>) -> Vec<String> {
    const BALANCE: &str = "(p.subtotal - COALESCE(p.returned_total, 0) - COALESCE((SELECT SUM(a.allocated_amount) FROM supplier_payment_allocations a WHERE a.purchase_id = p.id), 0))";
    const OUTSTANDING: &str = "p.status NOT IN ('DRAFT', 'MANUFACTURING', 'SENT', 'RECEIVING', 'CANCELLED', 'PAID', 'FULLY_RETURNED')";
    statuses
        .unwrap_or(&[])
        .iter()
        .filter_map(|status| match status.to_uppercase().as_str() {
            "CONFIRMED" => Some("p.status = 'CONFIRMED'".to_string()),
            "PARTIALLY_PAID" => Some("p.status = 'PARTIALLY_PAID'".to_string()),
            "PAID" => Some("p.status = 'PAID'".to_string()),
            "CANCELLED" => Some("p.status = 'CANCELLED'".to_string()),
            "OVERDUE" => Some(format!("{OUTSTANDING} AND p.due_date < CURRENT_DATE AND {BALANCE} > 0")),
            "CURRENT" => Some(format!("{OUTSTANDING} AND p.due_date >= CURRENT_DATE AND {BALANCE} > 0")),
            _ => None,
        })
        .collect()
}

fn to_f64(value: &Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

#[derive(Clone, Default)]
pub struct PayablesRepositoryAdapter;

impl PayablesRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn find_summary(&self) -> FinanceResult<PayablesSummaryResponse> {
        let connection = db::default_connection()?;
        let total_debt: Decimal = connection
            .query(AssertSqlSafe(format!(
                "SELECT COALESCE(SUM(d.total_debt), 0) FROM ({DEBT_SUBQUERY}) d"
            )))
            .scalar::<Decimal>()
            .await?
            .unwrap_or_else(|| Decimal::from(0));
        let suppliers: i64 = connection
            .query(AssertSqlSafe(format!(
                "SELECT COUNT(DISTINCT d.supplier_id) FROM ({DEBT_SUBQUERY}) d"
            )))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let purchases: i64 = connection
            .query(AssertSqlSafe(format!(
                "SELECT COALESCE(SUM(d.purchase_count), 0) FROM ({DEBT_SUBQUERY}) d"
            )))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(PayablesSummaryResponse {
            total_debt: to_f64(&total_debt),
            total_suppliers_with_debt: suppliers,
            total_purchases_with_debt: purchases,
            calculated_at: current_timestamp().await?,
        })
    }

    pub async fn find_suppliers_with_debt(
        &self,
        search: Option<String>,
        page: i64,
        size: i64,
        sort: Option<String>,
        action: Option<SupplierDebtAction>,
        statuses: Option<Vec<String>>,
        payment_type: Option<String>,
        due_status: Option<String>,
        return_status: Option<Vec<String>>,
        date_from: Option<String>,
        date_to: Option<String>,
    ) -> FinanceResult<PageResponse<SupplierDebtListResponse>> {
        let (content, total) = self
            .query_suppliers_with_debt(
                search,
                page,
                size,
                sort,
                action,
                statuses,
                payment_type,
                due_status,
                return_status,
                date_from,
                date_to,
                true,
            )
            .await?;
        let total = total.unwrap_or(content.len() as i64);
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn find_suppliers_with_debt_report(&self, limit: i64) -> FinanceResult<Vec<SupplierDebtListResponse>> {
        let (content, _) = self
            .query_suppliers_with_debt(None, 0, limit, None, None, None, None, None, None, None, None, false)
            .await?;
        Ok(content)
    }

    async fn query_suppliers_with_debt(
        &self,
        search: Option<String>,
        page: i64,
        size: i64,
        sort: Option<String>,
        action: Option<SupplierDebtAction>,
        statuses: Option<Vec<String>>,
        payment_type: Option<String>,
        due_status: Option<String>,
        return_status: Option<Vec<String>>,
        date_from: Option<String>,
        date_to: Option<String>,
        include_count: bool,
    ) -> FinanceResult<(Vec<SupplierDebtListResponse>, Option<i64>)> {
        let pattern = search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{value}%"));
        let mut base = String::from(
            "FROM suppliers s
             JOIN (",
        );
        base.push_str(DEBT_SUBQUERY);
        base.push_str(
            ") d ON d.supplier_id = s.id
             LEFT JOIN supplier_balances sb ON sb.supplier_id = s.id
             LEFT JOIN (
                 SELECT supplier_id, SUM(amount) AS pending_amount
                 FROM supplier_payments
                 WHERE status = 'PENDING'
                 GROUP BY supplier_id
             ) pend ON pend.supplier_id = s.id
             WHERE ($1::text IS NULL OR s.legal_name ILIKE $1 OR s.alias ILIKE $1 OR s.rif ILIKE $1)",
        );
        if action == Some(SupplierDebtAction::Refund) {
            base.push_str(" AND COALESCE(sb.total_balance, 0) > 0");
        }
        if matches!(
            action,
            Some(SupplierDebtAction::PayAll | SupplierDebtAction::PayPartial | SupplierDebtAction::PayWithValidation)
        ) {
            base.push_str(" AND d.total_debt > 0 AND COALESCE(pend.pending_amount, 0) <= 0");
        }
        let purchase_conditions = supplier_purchase_filter_conditions(
            statuses.as_deref(),
            payment_type.as_deref(),
            due_status.as_deref(),
            return_status.as_deref(),
            date_from.as_deref(),
            date_to.as_deref(),
        );
        if !purchase_conditions.is_empty() {
            base.push_str(&format!(
                " AND EXISTS (SELECT 1 FROM purchases p WHERE p.supplier_id = s.id AND {})",
                purchase_conditions.join(" AND ")
            ));
        }
        let order = order_by(sort.as_deref());
        let search_order = if pattern.is_some() {
            "CASE WHEN s.legal_name ILIKE substring($1::text from 2) OR s.alias ILIKE substring($1::text from 2) OR s.rif ILIKE substring($1::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let select_sql = format!(
            "SELECT s.id, s.legal_name, s.alias, s.rif, d.total_debt,
                COALESCE(pend.pending_amount, 0) AS pending_amount,
                d.purchase_count, to_char(d.oldest_due, 'YYYY-MM-DD') AS oldest_due,
                s.credit_days, s.credit_limit,
                GREATEST(s.credit_limit - d.total_debt + COALESCE(sb.total_balance, 0), 0) AS available_credit,
                COALESCE(sb.total_balance, 0) AS supplier_balance
             {base} ORDER BY {search_order}{order} LIMIT $2 OFFSET $3"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            legal_name: String,
            alias: String,
            rif: String,
            total_debt: Decimal,
            pending_amount: Decimal,
            purchase_count: i64,
            oldest_due: Option<String>,
            credit_days: i32,
            credit_limit: Decimal,
            available_credit: Decimal,
            supplier_balance: Decimal,
        }
        let connection = db::default_connection()?;
        let total = if include_count {
            Some(
                connection
                    .query(AssertSqlSafe(format!("SELECT COUNT(*) {base}")))
                    .bind(pattern.clone())
                    .scalar::<i64>()
                    .await?
                    .unwrap_or(0),
            )
        } else {
            None
        };
        let offset = page * size;
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(select_sql))
            .bind(pattern)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| SupplierDebtListResponse {
                supplier_id: row.id,
                supplier_name: row.legal_name,
                supplier_alias: row.alias,
                supplier_rif: row.rif,
                total_debt: to_f64(&row.total_debt),
                pending_payments_amount: to_f64(&row.pending_amount),
                pending_purchases_count: row.purchase_count,
                oldest_due_date: row.oldest_due,
                credit_days: row.credit_days,
                credit_limit: to_f64(&row.credit_limit),
                available_credit: to_f64(&row.available_credit),
                supplier_balance: to_f64(&row.supplier_balance),
            })
            .collect();
        Ok((content, total))
    }

    pub async fn find_supplier_debt(&self, supplier_id: Uuid) -> FinanceResult<SupplierDebtSummaryResponse> {
        let sql = format!(
            "SELECT s.id, s.legal_name, s.alias, s.rif,
                (SELECT ph.phone FROM supplier_phones ph WHERE ph.supplier_id = s.id LIMIT 1) AS supplier_phone,
                (SELECT em.email FROM supplier_emails em WHERE em.supplier_id = s.id LIMIT 1) AS supplier_email,
                COALESCE(d.total_debt, 0) AS total_debt,
                COALESCE(pend.pending_amount, 0) AS pending_amount,
                s.credit_days, s.credit_limit,
                COALESCE(sb.total_balance, 0) AS supplier_balance,
                COALESCE(pend.pending_count, 0) AS pending_count
             FROM suppliers s
             LEFT JOIN ({DEBT_SUBQUERY}) d ON d.supplier_id = s.id
             LEFT JOIN supplier_balances sb ON sb.supplier_id = s.id
             LEFT JOIN (
                 SELECT supplier_id, SUM(amount) AS pending_amount, COUNT(*) AS pending_count
                 FROM supplier_payments
                 WHERE status = 'PENDING'
                 GROUP BY supplier_id
             ) pend ON pend.supplier_id = s.id
             WHERE s.id = $1"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            legal_name: String,
            alias: String,
            rif: String,
            supplier_phone: Option<String>,
            supplier_email: Option<String>,
            total_debt: Decimal,
            pending_amount: Decimal,
            credit_days: i32,
            credit_limit: Decimal,
            supplier_balance: Decimal,
            pending_count: i64,
        }
        let row: Option<Row> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(supplier_id)
            .select_one_as()
            .await?;
        let row = row.ok_or_else(|| FinanceError::Validation(format!("Supplier not found: {supplier_id}")))?;
        let purchases = self
            .find_supplier_purchases(supplier_id, None, None, 0, 500, false)
            .await?
            .content;
        let total_debt = row.total_debt.clone();
        let credit_limit = row.credit_limit.clone();
        let balance = row.supplier_balance.clone();
        let mut available = credit_limit.clone() - total_debt.clone() + balance.clone();
        if available < Decimal::from(0) {
            available = Decimal::from(0);
        }
        Ok(SupplierDebtSummaryResponse {
            supplier_id: row.id,
            supplier_name: row.legal_name,
            supplier_alias: row.alias,
            supplier_rif: row.rif,
            supplier_phone: row.supplier_phone,
            supplier_email: row.supplier_email,
            total_debt: to_f64(&total_debt),
            pending_payments_amount: to_f64(&row.pending_amount),
            available_debt: to_f64(&available),
            credit_days: row.credit_days,
            credit_limit: to_f64(&credit_limit),
            available_credit: to_f64(&available),
            supplier_balance: to_f64(&balance),
            purchases_with_debt: purchases,
            pending_payments_count: row.pending_count,
        })
    }

    pub async fn find_supplier_purchases(
        &self,
        supplier_id: Uuid,
        search: Option<String>,
        status: Option<String>,
        page: i64,
        size: i64,
        include_non_debt: bool,
    ) -> FinanceResult<PageResponse<SupplierPurchaseDebtResponse>> {
        let pattern = search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{value}%"));
        let status = status.filter(|value| !value.trim().is_empty());
        let mut where_sql = String::from("WHERE p.supplier_id = $1");
        if !include_non_debt {
            where_sql.push_str(
                " AND p.status NOT IN ('DRAFT', 'MANUFACTURING', 'SENT', 'RECEIVING', 'CANCELLED', 'PAID', 'FULLY_RETURNED')",
            );
            where_sql.push_str(" AND (p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0)) > 0");
        }
        where_sql.push_str(" AND ($2::text IS NULL OR p.status = $2)");
        where_sql.push_str(" AND ($3::text IS NULL OR p.purchase_number ILIKE $3)");
        let from_sql = "FROM purchases p
            LEFT JOIN (
                SELECT purchase_id, SUM(allocated_amount) AS paid
                FROM supplier_payment_allocations
                GROUP BY purchase_id
            ) pa ON pa.purchase_id = p.id";
        let connection = db::default_connection()?;
        let total: i64 = connection
            .query(AssertSqlSafe(format!("SELECT COUNT(*) {from_sql} {where_sql}")))
            .bind(supplier_id)
            .bind(status.clone())
            .bind(pattern.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let search_order = if pattern.is_some() {
            "CASE WHEN p.purchase_number ILIKE substring($3::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let select_sql = format!(
            "SELECT p.id, p.purchase_number, p.status, p.payment_type,
                to_char(p.issue_date, 'YYYY-MM-DD') AS issue_date,
                to_char(p.due_date, 'YYYY-MM-DD') AS due_date,
                p.subtotal, COALESCE(p.returned_total, 0) AS returned_total,
                COALESCE(pa.paid, 0) AS total_paid,
                p.subtotal - COALESCE(p.returned_total, 0) AS total,
                p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0) AS balance,
                (SELECT sp.id FROM supplier_payment_allocations a
                 JOIN supplier_payments sp ON sp.id = a.payment_id
                 WHERE a.purchase_id = p.id AND sp.status = 'PENDING' LIMIT 1) AS pending_payment_id,
                (SELECT sp.status FROM supplier_payment_allocations a
                 JOIN supplier_payments sp ON sp.id = a.payment_id
                 WHERE a.purchase_id = p.id AND sp.status = 'PENDING' LIMIT 1) AS pending_payment_status
             {from_sql} {where_sql}
             ORDER BY {search_order}p.issue_date DESC, p.created_at DESC LIMIT $4 OFFSET $5"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            purchase_number: String,
            status: String,
            payment_type: Option<String>,
            issue_date: Option<String>,
            due_date: Option<String>,
            subtotal: Decimal,
            returned_total: Decimal,
            total_paid: Decimal,
            total: Decimal,
            balance: Decimal,
            pending_payment_id: Option<Uuid>,
            pending_payment_status: Option<String>,
        }
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(select_sql))
            .bind(supplier_id)
            .bind(status)
            .bind(pattern)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| SupplierPurchaseDebtResponse {
                purchase_id: row.id,
                purchase_number: row.purchase_number,
                status: row.status,
                payment_type: row.payment_type,
                issue_date: row.issue_date,
                due_date: row.due_date,
                subtotal: to_f64(&row.subtotal),
                returned_total: to_f64(&row.returned_total),
                total_paid: to_f64(&row.total_paid),
                total: to_f64(&row.total),
                balance: to_f64(&row.balance),
                pending_payment_id: row.pending_payment_id,
                pending_payment_status: row.pending_payment_status,
            })
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn find_payment_history(
        &self,
        search: Option<String>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PayablePaymentHistoryResponse>> {
        self.find_payments(None, None, search, page, size).await
    }

    pub async fn find_supplier_payment_history(
        &self,
        supplier_id: Uuid,
        purchase_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PayablePaymentHistoryResponse>> {
        self.find_payments(Some(supplier_id), purchase_id, None, page, size)
            .await
    }

    async fn find_payments(
        &self,
        supplier_id: Option<Uuid>,
        purchase_id: Option<Uuid>,
        search: Option<String>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PayablePaymentHistoryResponse>> {
        let pattern = search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{value}%"));
        let where_sql = "WHERE ($1::uuid IS NULL OR sp.supplier_id = $1)
            AND ($2::uuid IS NULL OR EXISTS (
                SELECT 1 FROM supplier_payment_allocations a
                WHERE a.payment_id = sp.id AND a.purchase_id = $2
            ))
            AND ($3::text IS NULL OR sp.payment_number ILIKE $3 OR s.legal_name ILIKE $3)";
        let connection = db::default_connection()?;
        let total: i64 = connection
            .query(AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM supplier_payments sp JOIN suppliers s ON s.id = sp.supplier_id {where_sql}"
            )))
            .bind(supplier_id)
            .bind(purchase_id)
            .bind(pattern.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let search_order = if pattern.is_some() {
            "CASE WHEN sp.payment_number ILIKE substring($3::text from 2) OR s.legal_name ILIKE substring($3::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let data_sql = format!(
            "SELECT sp.id, sp.payment_number, sp.supplier_id, s.legal_name,
                sp.amount, COALESCE(sp.applied_amount, 0) AS applied_amount, pm.name,
                sp.status, sp.source, sp.reference_number,
                to_char(sp.payment_date, 'YYYY-MM-DD') AS payment_date, sp.notes, sp.voucher_path,
                to_char(sp.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                sp.created_by_name,
                (SELECT p.purchase_number FROM supplier_payment_allocations a
                 JOIN purchases p ON p.id = a.purchase_id
                 WHERE a.payment_id = sp.id LIMIT 1) AS purchase_number
             FROM supplier_payments sp
             JOIN suppliers s ON s.id = sp.supplier_id
             LEFT JOIN payment_methods pm ON pm.id = sp.payment_method_id
             {where_sql}
             ORDER BY {search_order}sp.created_at DESC LIMIT $4 OFFSET $5"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            payment_number: String,
            supplier_id: Uuid,
            legal_name: String,
            amount: Decimal,
            applied_amount: Decimal,
            name: Option<String>,
            status: String,
            source: String,
            reference_number: Option<String>,
            payment_date: Option<String>,
            notes: Option<String>,
            voucher_path: Option<String>,
            created_at: Option<String>,
            created_by_name: Option<String>,
            purchase_number: Option<String>,
        }
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(data_sql))
            .bind(supplier_id)
            .bind(purchase_id)
            .bind(pattern)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| PayablePaymentHistoryResponse {
                id: row.id,
                payment_number: row.payment_number,
                supplier_id: row.supplier_id,
                supplier_name: row.legal_name,
                amount: to_f64(&row.amount),
                applied_amount: to_f64(&row.applied_amount),
                payment_method_name: row.name,
                status: row.status,
                source: row.source,
                reference_number: row.reference_number,
                payment_date: row.payment_date,
                notes: row.notes,
                voucher_url: row
                    .voucher_path
                    .as_ref()
                    .map(|path| format!("/api/files/{path}")),
                created_at: row.created_at,
                created_by_name: row.created_by_name,
                purchase_number: row.purchase_number,
            })
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}

fn order_by(sort: Option<&str>) -> String {
    let raw = sort.filter(|value| !value.trim().is_empty()).unwrap_or("totalDebt");
    let field = raw.split(',').next().unwrap_or("totalDebt");
    let column = match field {
        "supplierName" => "s.legal_name",
        "creditLimit" => "s.credit_limit",
        "availableCredit" => "available_credit",
        "pendingPurchasesCount" => "d.purchase_count",
        _ => "d.total_debt",
    };
    let ascending = sort.is_some_and(|value| value.contains("asc"));
    format!("{column} {}", if ascending { "ASC" } else { "DESC" })
}
