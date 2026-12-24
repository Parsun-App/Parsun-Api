use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::receivables::application::customer_debt::use_case::customer_debt_action::CustomerDebtAction;
use crate::features::finance::treasury::receivables::application::dto::response::customer_debt_list_response::CustomerDebtListResponse;
use crate::features::finance::treasury::receivables::application::dto::response::customer_debt_summary_response::CustomerDebtSummaryResponse;
use crate::features::finance::treasury::receivables::application::dto::response::customer_invoice_debt_response::{
    CustomerInvoiceDebtResponse, PendingPaymentSummaryResponse,
};
use crate::features::finance::treasury::receivables::application::dto::response::pending_payment_response::{PendingPaymentResponse, PendingPaymentSplitResponse};
use crate::features::finance::treasury::receivables::application::dto::response::receivables_summary_response::ReceivablesSummaryResponse;
use crate::features::finance::treasury::receivables::application::ports::out::model::accounts_receivable_row::AccountsReceivableRow;
use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::shared::utils::current_timestamp;
use crate::shared::dto::PageResponse;

fn to_f64(value: &Decimal) -> f64 {
    value.to_f64().unwrap_or(0.0)
}

const INVOICE_SUMS: &str = "LEFT JOIN (
        SELECT p_allocs.invoice_id, SUM(p_allocs.allocated_amount) AS total_paid
        FROM payment_allocations p_allocs
        JOIN payments pay ON pay.id = p_allocs.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED')
        GROUP BY p_allocs.invoice_id
    ) pa ON i.id = pa.invoice_id
    LEFT JOIN (
        SELECT cn2.invoice_id, SUM(cn2.amount) AS total_credit
        FROM credit_notes cn2
        GROUP BY cn2.invoice_id
    ) cn ON cn.invoice_id = i.id
    LEFT JOIN (
        SELECT dn2.invoice_id, SUM(dn2.amount) AS total_debit
        FROM debit_notes dn2
        GROUP BY dn2.invoice_id
    ) dn ON dn.invoice_id = i.id";

const BALANCE_EXPR: &str = "(i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0) - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0))";

#[derive(Clone, Default)]
pub struct ReceivablesRepositoryAdapter;

impl ReceivablesRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn find_summary(&self) -> FinanceResult<ReceivablesSummaryResponse> {
        let connection = db::default_connection()?;
        let total_debt: Decimal = connection
            .query(AssertSqlSafe(format!(
                "SELECT COALESCE(SUM({BALANCE_EXPR}), 0) FROM invoices i {INVOICE_SUMS}
                 WHERE i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID') AND i.status <> 'FULLY_RETURNED'
                   AND {BALANCE_EXPR} > 0"
            )))
            .scalar::<Decimal>()
            .await?
            .unwrap_or_else(|| Decimal::from(0));
        let customers_with_debt: i64 = connection
            .query(AssertSqlSafe(format!(
                "SELECT COUNT(DISTINCT i.customer_id) FROM invoices i {INVOICE_SUMS}
                 WHERE i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID') AND i.status <> 'FULLY_RETURNED'
                   AND {BALANCE_EXPR} > 0"
            )))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let invoices_with_debt: i64 = connection
            .query(AssertSqlSafe(format!(
                "SELECT COUNT(DISTINCT i.id) FROM invoices i {INVOICE_SUMS}
                 WHERE i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID') AND i.status <> 'FULLY_RETURNED'
                   AND {BALANCE_EXPR} > 0"
            )))
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        #[derive(Debug, db::FromRow)]
        struct BreakdownRow {
            overdue_debt: Decimal,
            current_debt: Decimal,
        }
        let breakdown: Option<BreakdownRow> = connection
            .query(AssertSqlSafe(format!(
                "SELECT
                    COALESCE(SUM(CASE WHEN b.due_date IS NOT NULL AND b.due_date < CURRENT_DATE THEN b.balance ELSE 0 END), 0) AS overdue_debt,
                    COALESCE(SUM(CASE WHEN b.due_date IS NULL OR b.due_date >= CURRENT_DATE THEN b.balance ELSE 0 END), 0) AS current_debt
                 FROM (
                    SELECT i.id AS id, i.customer_id AS customer_id, i.due_date AS due_date,
                        {BALANCE_EXPR} AS balance
                    FROM invoices i {INVOICE_SUMS}
                    WHERE i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID') AND i.status <> 'FULLY_RETURNED'
                 ) b WHERE b.balance > 0"
            )))
            .select_one_as()
            .await?;
        let breakdown = breakdown.unwrap_or(BreakdownRow {
            overdue_debt: Decimal::from(0),
            current_debt: Decimal::from(0),
        });
        Ok(ReceivablesSummaryResponse {
            total_debt: to_f64(&total_debt),
            total_customers_with_debt: customers_with_debt,
            total_invoices_with_debt: invoices_with_debt,
            overdue_debt: to_f64(&breakdown.overdue_debt),
            current_debt: to_f64(&breakdown.current_debt),
            calculated_at: current_timestamp().await?,
        })
    }

    pub async fn find_customers_with_debt(
        &self,
        search: Option<String>,
        page: i64,
        size: i64,
        sort: Option<String>,
        action: Option<CustomerDebtAction>,
        statuses: Option<Vec<String>>,
        payment_type: Option<String>,
        due_status: Option<String>,
        return_status: Option<Vec<String>>,
        date_from: Option<String>,
        date_to: Option<String>,
    ) -> FinanceResult<PageResponse<CustomerDebtListResponse>> {
        let search_blank = search.as_deref().map(str::trim).filter(|value| !value.is_empty());
        let pattern = search_blank.map(|value| format!("%{value}%"));
        let mut query_sql = format!(
            "SELECT c.id, c.legal_name, c.rif,
                COALESCE(d.total_debt, 0) AS total_debt,
                COALESCE(pending.pending_amount, 0) AS pending_amount,
                COALESCE(d.invoice_count, 0) AS invoice_count,
                to_char(d.oldest_invoice_date, 'YYYY-MM-DD') AS oldest_invoice_date,
                c.credit_limit,
                GREATEST(c.credit_limit - COALESCE(d.total_debt, 0) + COALESCE(cb.total_balance, 0), 0) AS available_credit,
                COALESCE(cb.total_balance, 0) AS customer_balance
             FROM customers c
             LEFT JOIN customer_balances cb ON cb.customer_id = c.id
             LEFT JOIN (
                SELECT i.customer_id,
                    SUM(i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                        - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0)) AS total_debt,
                    COUNT(DISTINCT i.id) AS invoice_count,
                    MIN(i.due_date) AS oldest_invoice_date
                FROM invoices i {INVOICE_SUMS}
                WHERE i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID') AND i.status <> 'FULLY_RETURNED'
                GROUP BY i.customer_id
             ) d ON d.customer_id = c.id
             LEFT JOIN (
                SELECT customer_id, SUM(amount) AS pending_amount
                FROM payments WHERE status = 'PENDING'
                GROUP BY customer_id
             ) pending ON pending.customer_id = c.id
             WHERE ($1::text IS NULL OR c.legal_name ILIKE $1 OR c.alias ILIKE $1 OR c.rif ILIKE $1)",
        );
        if let Some(action) = action {
            match action {
                CustomerDebtAction::PayAll | CustomerDebtAction::PayPartial | CustomerDebtAction::PayWithValidation => {
                    query_sql.push_str(" AND COALESCE(d.total_debt, 0) - COALESCE(pending.pending_amount, 0) > 0");
                }
                CustomerDebtAction::Refund => {
                    query_sql.push_str(" AND COALESCE(cb.total_balance, 0) > 0");
                }
            }
        }
        let invoice_conditions = customer_invoice_filter_conditions(
            statuses.as_deref(),
            payment_type.as_deref(),
            due_status.as_deref(),
            return_status.as_deref(),
            date_from.as_deref(),
            date_to.as_deref(),
        );
        if !invoice_conditions.is_empty() {
            query_sql.push_str(&format!(
                " AND EXISTS (SELECT 1 FROM invoices i {INVOICE_SUMS} WHERE i.customer_id = c.id AND {})",
                invoice_conditions.join(" AND ")
            ));
        }
        let order = customer_order(sort.as_deref());
        let search_order = if pattern.is_some() {
            "CASE WHEN c.legal_name ILIKE substring($1::text from 2) OR c.alias ILIKE substring($1::text from 2) OR c.rif ILIKE substring($1::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let query_without_order = query_sql.clone();
        query_sql.push_str(&format!(" ORDER BY {search_order}{order} LIMIT $2 OFFSET $3"));
        let connection = db::default_connection()?;
        let total: i64 = if action.is_some() || !invoice_conditions.is_empty() {
            let count_sql = format!("SELECT COUNT(*) FROM ({query_without_order}) eligible_customers");
            connection
                .query(AssertSqlSafe(count_sql))
                .bind(pattern.clone())
                .scalar::<i64>()
                .await?
                .unwrap_or(0)
        } else if let Some(pattern) = pattern.clone() {
            connection
                .query(AssertSqlSafe(
                    "SELECT COUNT(*) FROM customers c WHERE c.legal_name ILIKE $1 OR c.alias ILIKE $1 OR c.rif ILIKE $1".to_string(),
                ))
                .bind(pattern)
                .scalar::<i64>()
                .await?
                .unwrap_or(0)
        } else {
            connection
                .query(AssertSqlSafe("SELECT COUNT(*) FROM customers".to_string()))
                .scalar::<i64>()
                .await?
                .unwrap_or(0)
        };
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            legal_name: String,
            rif: String,
            total_debt: Decimal,
            pending_amount: Decimal,
            invoice_count: i64,
            oldest_invoice_date: Option<String>,
            credit_limit: Decimal,
            available_credit: Decimal,
            customer_balance: Decimal,
        }
        let offset = page * size;
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(query_sql))
            .bind(pattern)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| CustomerDebtListResponse {
                customer_id: row.id,
                customer_name: row.legal_name,
                customer_rif: row.rif,
                total_debt: to_f64(&row.total_debt),
                pending_payments_amount: to_f64(&row.pending_amount),
                pending_invoices_count: row.invoice_count,
                oldest_invoice_date: row.oldest_invoice_date,
                credit_limit: to_f64(&row.credit_limit),
                available_credit: to_f64(&row.available_credit),
                customer_balance: to_f64(&row.customer_balance),
            })
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn find_customer_debt(&self, customer_id: Uuid) -> FinanceResult<CustomerDebtSummaryResponse> {
        let connection = db::default_connection()?;
        #[derive(Debug, db::FromRow)]
        struct ProfileRow {
            legal_name: String,
            alias: String,
            rif: String,
            credit_limit: Decimal,
            balance: Decimal,
            phone: Option<String>,
            email: Option<String>,
        }
        let profile: Option<ProfileRow> = connection
            .query(AssertSqlSafe(
                "SELECT c.legal_name, c.alias, c.rif, c.credit_limit,
                    COALESCE(cb.total_balance, 0) AS balance,
                    (SELECT ph.phone FROM customer_phones ph WHERE ph.customer_id = c.id LIMIT 1) AS phone,
                    (SELECT em.email FROM customer_emails em WHERE em.customer_id = c.id LIMIT 1) AS email
                 FROM customers c LEFT JOIN customer_balances cb ON cb.customer_id = c.id
                 WHERE c.id = $1"
                    .to_string(),
            ))
            .bind(customer_id)
            .select_one_as()
            .await?;
        #[derive(Debug, db::FromRow)]
        struct DebtRow {
            total_debt: Decimal,
            invoice_count: i64,
        }
        let debt: DebtRow = connection
            .query(AssertSqlSafe(
                "WITH customer_debt AS (
                    SELECT (i.subtotal - COALESCE(i.returned_total, 0)
                        - COALESCE((SELECT SUM(pa.allocated_amount) FROM payment_allocations pa
                            JOIN payments pay ON pay.id = pa.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED')
                            WHERE pa.invoice_id = i.id), 0)
                        - COALESCE((SELECT SUM(cn.amount) FROM credit_notes cn WHERE cn.invoice_id = i.id), 0)
                        + COALESCE((SELECT SUM(dn.amount) FROM debit_notes dn WHERE dn.invoice_id = i.id), 0)) AS balance
                    FROM invoices i
                    WHERE i.customer_id = $1 AND i.status NOT IN ('CANCELLED', 'DRAFT')
                      AND i.status <> 'FULLY_RETURNED'
                 )
                 SELECT COALESCE(SUM(balance), 0) AS total_debt, COUNT(*) AS invoice_count
                 FROM customer_debt WHERE balance > 0".to_string(),
            ))
            .bind(customer_id)
            .select_one_as()
            .await?
            .unwrap_or(DebtRow { total_debt: Decimal::from(0), invoice_count: 0 });
        let total_debt = debt.total_debt;
        let credit_limit = profile
            .as_ref()
            .map(|row| row.credit_limit.clone())
            .unwrap_or_else(|| Decimal::from(0));
        let mut available_debt = if profile.is_some() {
            credit_limit.clone() - total_debt.clone()
        } else {
            Decimal::from(0)
        };
        if available_debt < Decimal::from(0) {
            available_debt = Decimal::from(0);
        }
        let customer_balance = profile
            .as_ref()
            .map(|row| row.balance.clone())
            .unwrap_or_else(|| Decimal::from(0));
        let available_credit = available_debt.clone() + customer_balance.clone();
        #[derive(Debug, db::FromRow)]
        struct PendingRow {
            pending_amount: Decimal,
            pending_count: i64,
        }
        let pending: PendingRow = connection
            .query(AssertSqlSafe(
                "SELECT COALESCE(SUM(amount), 0) AS pending_amount, COUNT(*) AS pending_count
                 FROM payments WHERE customer_id = $1 AND status = 'PENDING'"
                    .to_string(),
            ))
            .bind(customer_id)
            .select_one_as()
            .await?
            .unwrap_or(PendingRow {
                pending_amount: Decimal::from(0),
                pending_count: 0,
            });
        Ok(CustomerDebtSummaryResponse {
            customer_id,
            customer_name: profile.as_ref().map(|row| row.legal_name.clone()),
            customer_alias: profile.as_ref().map(|row| row.alias.clone()),
            customer_rif: profile.as_ref().map(|row| row.rif.clone()),
            customer_phone: profile.as_ref().and_then(|row| row.phone.clone()),
            customer_email: profile.as_ref().and_then(|row| row.email.clone()),
            total_debt: to_f64(&total_debt),
            pending_payments_amount: to_f64(&pending.pending_amount),
            available_debt: to_f64(&available_debt),
            credit_limit: to_f64(&credit_limit),
            available_credit: to_f64(&available_credit),
            customer_balance: to_f64(&customer_balance),
            invoices_with_debt: debt.invoice_count,
            pending_payments_count: pending.pending_count,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn find_customer_invoices(
        &self,
        customer_id: Uuid,
        search: Option<String>,
        statuses: Option<Vec<String>>,
        return_statuses: Option<Vec<String>>,
        due_status: Option<String>,
        payment_type: Option<String>,
        date_from: Option<String>,
        date_to: Option<String>,
        sort: Option<String>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<CustomerInvoiceDebtResponse>> {
        let pattern = search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{value}%"));
        let selected_statuses: Vec<String> = statuses
            .unwrap_or_default()
            .into_iter()
            .filter_map(|value| match value.trim().to_uppercase().as_str() {
                "DRAFT" => Some("DRAFT"),
                "PENDING_PAYMENT" => Some("PENDING_PAYMENT"),
                "PARTIALLY_PAID" => Some("PARTIALLY_PAID"),
                "PAID" => Some("PAID"),
                "CANCELLED" => Some("CANCELLED"),
                "FULLY_RETURNED" => Some("FULLY_RETURNED"),
                _ => None,
            })
            .map(str::to_string)
            .collect();
        let mut where_cond = if selected_statuses.is_empty() {
            String::from("TRUE")
        } else {
            let list = selected_statuses
                .iter()
                .map(|value| format!("'{value}'"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("b.status IN ({list})")
        };
        if let Some(payment_type) = payment_type.filter(|value| !value.trim().is_empty()) {
            let normalized = payment_type.trim().to_uppercase();
            if matches!(normalized.as_str(), "CASH" | "CREDIT") {
                where_cond.push_str(&format!(" AND LOWER(b.payment_type) = LOWER('{normalized}')"));
            }
        }
        if let Some(due_status) = due_status.filter(|value| !value.trim().is_empty()) {
            match due_status.trim().to_uppercase().as_str() {
                "OVERDUE" => where_cond.push_str(
                    " AND b.due_date < CURRENT_DATE AND b.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')",
                ),
                "CURRENT" => where_cond.push_str(
                    " AND (b.due_date IS NULL OR b.due_date >= CURRENT_DATE) AND b.status IN ('DRAFT', 'PENDING_PAYMENT', 'PARTIALLY_PAID')",
                ),
                _ => {}
            }
        }
        let return_values: Vec<String> = return_statuses
            .unwrap_or_default()
            .into_iter()
            .filter_map(|value| match value.trim().to_uppercase().as_str() {
                "NONE" => Some("none"),
                "PARTIAL" => Some("partial"),
                "FULL" => Some("full"),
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
            where_cond.push_str(&format!(" AND LOWER(COALESCE(b.return_status, 'NONE')) IN ({list})"));
        }
        if let Some(date_from) = safe_date_filter(date_from.as_deref()) {
            where_cond.push_str(&format!(" AND b.created_at >= '{date_from}'::date"));
        }
        if let Some(date_to) = safe_date_filter(date_to.as_deref()) {
            where_cond.push_str(&format!(" AND b.created_at < ('{date_to}'::date + INTERVAL '1 day')"));
        }
        where_cond.push_str(" AND ($2::text IS NULL OR b.invoice_number ILIKE $2)");
        let connection = db::default_connection()?;
        let base_cte = format!(
            "WITH customer_invoices AS (
                SELECT i.id, i.invoice_number, i.status, i.return_status, i.payment_type,
                    i.due_date, i.created_at,
                    i.subtotal, COALESCE(i.returned_total, 0) AS returned_total,
                    COALESCE(pa_sum.total_paid, 0) AS total_paid,
                    COALESCE(cn_sum.credit_applied, 0) AS credit_applied,
                    COALESCE(dn_sum.debit_applied, 0) AS debit_applied,
                    i.created_by, i.created_by_name,
                    COALESCE(il_sum.line_count, 0) AS line_count
                FROM invoices i
                LEFT JOIN LATERAL (
                    SELECT SUM(pa.allocated_amount) AS total_paid
                    FROM payment_allocations pa
                    JOIN payments pay ON pay.id = pa.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED')
                    WHERE pa.invoice_id = i.id
                ) pa_sum ON true
                LEFT JOIN LATERAL (
                    SELECT SUM(cn.amount) AS credit_applied
                    FROM credit_notes cn WHERE cn.invoice_id = i.id
                ) cn_sum ON true
                LEFT JOIN LATERAL (
                    SELECT SUM(dn.amount) AS debit_applied
                    FROM debit_notes dn WHERE dn.invoice_id = i.id
                ) dn_sum ON true
                LEFT JOIN LATERAL (
                    SELECT COUNT(*) AS line_count
                    FROM invoice_lines il WHERE il.invoice_id = i.id
                ) il_sum ON true
                WHERE i.customer_id = $1
             ),
             base AS (
                SELECT ci.*,
                    (ci.subtotal - ci.returned_total - ci.total_paid - ci.credit_applied + ci.debit_applied) AS balance,
                    (ci.subtotal - ci.returned_total - ci.credit_applied + ci.debit_applied) AS total
                FROM customer_invoices ci
             )"
        );
        let inner_order = customer_invoice_order(sort.as_deref(), "b");
        let outer_order = customer_invoice_order(sort.as_deref(), "pg");
        let inner_search_order = if pattern.is_some() {
            "CASE WHEN b.invoice_number ILIKE substring($2::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let outer_search_order = if pattern.is_some() {
            "CASE WHEN pg.invoice_number ILIKE substring($2::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let data_sql = format!(
            "{base_cte},
             page AS (
                SELECT b.*, COUNT(*) OVER() AS total_count
                FROM base b
                WHERE {where_cond}
                ORDER BY {inner_search_order}{inner_order}
                LIMIT $3 OFFSET $4
             )
             SELECT pg.id, pg.invoice_number, pg.status,
                to_char(pg.due_date, 'YYYY-MM-DD') AS due_date,
                to_char(pg.created_at, 'YYYY-MM-DD') AS invoice_date,
                pg.subtotal, pg.returned_total, pg.total_paid, pg.credit_applied, pg.debit_applied,
                pg.total, pg.balance,
                GREATEST(pg.balance - COALESCE(pend_sum.pending_amount, 0), 0) AS real_balance,
                pend.id AS pending_payment_id,
                pend.status AS pending_payment_status,
                pend.amount AS pending_payment_amount,
                pend.registered_at AS pending_payment_registered_at,
                pg.created_by AS merchant_id,
                pg.created_by_name AS merchant_name,
                pg.line_count,
                pg.total_count
             FROM page pg
             LEFT JOIN LATERAL (
                SELECT COALESCE(SUM(x.amount), 0) AS pending_amount
                FROM (
                    SELECT pt.amount
                    FROM payment_targets pt
                    JOIN payments pp ON pp.id = pt.payment_id
                    WHERE pt.invoice_id = pg.id AND pp.status = 'PENDING'
                    UNION ALL
                    SELECT pp.amount
                    FROM payments pp
                    WHERE pp.target_invoice_id = pg.id AND pp.status = 'PENDING'
                      AND NOT EXISTS (SELECT 1 FROM payment_targets pt WHERE pt.payment_id = pp.id)
                ) x
             ) pend_sum ON true
             LEFT JOIN LATERAL (
                SELECT x.id, x.amount, x.status, x.registered_at
                FROM (
                    SELECT pt.payment_id AS id, pt.amount, pp.status,
                        to_char(pp.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS registered_at,
                        pp.created_at AS sort_created
                    FROM payment_targets pt
                    JOIN payments pp ON pp.id = pt.payment_id
                    WHERE pt.invoice_id = pg.id AND pp.status = 'PENDING'
                    UNION ALL
                    SELECT pp.id AS id, pp.amount, pp.status,
                        to_char(pp.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS registered_at,
                        pp.created_at AS sort_created
                    FROM payments pp
                    WHERE pp.target_invoice_id = pg.id AND pp.status = 'PENDING'
                      AND NOT EXISTS (SELECT 1 FROM payment_targets pt WHERE pt.payment_id = pp.id)
                ) x
                ORDER BY x.sort_created DESC, x.id DESC
                LIMIT 1
             ) pend ON true
             ORDER BY {outer_search_order}{outer_order}"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            invoice_number: String,
            status: String,
            due_date: Option<String>,
            invoice_date: Option<String>,
            subtotal: Decimal,
            returned_total: Decimal,
            total_paid: Decimal,
            credit_applied: Decimal,
            debit_applied: Decimal,
            total: Decimal,
            balance: Decimal,
            real_balance: Decimal,
            pending_payment_id: Option<Uuid>,
            pending_payment_status: Option<String>,
            pending_payment_amount: Option<Decimal>,
            pending_payment_registered_at: Option<String>,
            merchant_id: Option<Uuid>,
            merchant_name: Option<String>,
            line_count: i64,
            total_count: i64,
        }
        let offset = page * size;
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(data_sql))
            .bind(customer_id)
            .bind(pattern.clone())
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let total = match rows.first() {
            Some(row) => row.total_count,
            None if offset == 0 => 0,
            None => {
                let count_sql = format!("{base_cte} SELECT COUNT(*) FROM base b WHERE {where_cond}");
                connection
                    .query(AssertSqlSafe(count_sql))
                    .bind(customer_id)
                    .bind(pattern)
                    .scalar::<i64>()
                    .await?
                    .unwrap_or(0)
            }
        };
        let content = rows
            .into_iter()
            .map(|row| {
                let real_balance = to_f64(&row.real_balance);
                let pending_status = row.pending_payment_status.clone();
                let display_status = if row.pending_payment_id.is_some() {
                    if real_balance <= 0.0 {
                        "PENDING_APPROVAL".to_string()
                    } else {
                        "PARTIAL_PENDING_APPROVAL".to_string()
                    }
                } else {
                    row.status.clone()
                };
                let pending_payment = row.pending_payment_id.map(|id| PendingPaymentSummaryResponse {
                    id,
                    amount: row.pending_payment_amount.as_ref().map(to_f64).unwrap_or(0.0),
                    status: pending_status.clone().unwrap_or_else(|| "PENDING".to_string()),
                    registered_at: row.pending_payment_registered_at.clone().unwrap_or_default(),
                });
                CustomerInvoiceDebtResponse {
                    invoice_id: row.id,
                    invoice_number: row.invoice_number,
                    status: row.status,
                    display_status,
                    invoice_date: row.invoice_date,
                    due_date: row.due_date,
                    subtotal: to_f64(&row.subtotal),
                    returned_total: to_f64(&row.returned_total),
                    total_paid: to_f64(&row.total_paid),
                    credit_applied: to_f64(&row.credit_applied),
                    debit_applied: to_f64(&row.debit_applied),
                    total: to_f64(&row.total),
                    balance: to_f64(&row.balance),
                    real_balance,
                    pending_payment,
                    pending_payment_id: row.pending_payment_id,
                    pending_payment_status: pending_status,
                    merchant_id: row.merchant_id,
                    merchant_name: row.merchant_name,
                    line_count: row.line_count,
                    has_delivery_file: None,
                }
            })
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn find_payment_history(
        &self,
        search: Option<String>,
        kind: Option<String>,
        customer_ids: Option<String>,
        date_from: Option<String>,
        date_to: Option<String>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        self.find_payments(
            None,
            None,
            None,
            search,
            kind.as_deref(),
            customer_ids.as_deref(),
            date_from.as_deref(),
            date_to.as_deref(),
            page,
            size,
        )
        .await
    }

    pub async fn find_customer_payment_history(
        &self,
        customer_id: Uuid,
        invoice_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        self.find_payments(Some(customer_id), invoice_id, None, None, None, None, None, None, page, size)
            .await
    }

    pub async fn find_pending_payments(
        &self,
        search: Option<String>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        self.find_payments(
            None,
            None,
            Some("PENDING"),
            search,
            None,
            None,
            None,
            None,
            page,
            size,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn find_payments(
        &self,
        customer_id: Option<Uuid>,
        invoice_id: Option<Uuid>,
        status: Option<&str>,
        search: Option<String>,
        kind: Option<&str>,
        customer_ids: Option<&str>,
        date_from: Option<&str>,
        date_to: Option<&str>,
        page: i64,
        size: i64,
    ) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        let pattern = search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{value}%"));
        let status_value = status.map(|value| value.to_owned());
        let is_advance: Option<bool> = kind.and_then(|value| match value.trim().to_uppercase().as_str() {
            "ADVANCE" => Some(true),
            "PAYMENT" | "REGULAR" | "NORMAL" => Some(false),
            _ => None,
        });
        let customer_ids = customer_ids
            .map(|value| {
                value
                    .split(',')
                    .filter_map(|part| Uuid::parse_str(part.trim()).ok())
                    .map(|id| id.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .filter(|value| !value.is_empty());
        let date_from = safe_date_filter(date_from);
        let date_to = safe_date_filter(date_to);
        let search_order = if pattern.is_some() {
            "CASE WHEN p.payment_number ILIKE substring($3::text from 2) OR c.legal_name ILIKE substring($3::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let where_sql = "WHERE ($1::uuid IS NULL OR p.customer_id = $1)
            AND ($2::uuid IS NULL OR EXISTS (
                SELECT 1 FROM payment_allocations pa3
                WHERE pa3.payment_id = p.id AND pa3.invoice_id = $2
            ) OR EXISTS (
                SELECT 1 FROM payment_targets pt3
                WHERE pt3.payment_id = p.id AND pt3.invoice_id = $2
            ))
            AND ($3::text IS NULL OR p.payment_number ILIKE $3 OR c.legal_name ILIKE $3 OR p.id IN (
                SELECT p2.id FROM payments p2
                JOIN invoices i ON i.invoice_number ILIKE $3 AND (
                    i.id = p2.target_invoice_id
                    OR EXISTS (SELECT 1 FROM payment_allocations pa4 WHERE pa4.payment_id = p2.id AND pa4.invoice_id = i.id)
                    OR EXISTS (SELECT 1 FROM payment_targets pt4 WHERE pt4.payment_id = p2.id AND pt4.invoice_id = i.id)
                )
            ))
            AND ($4::text IS NULL OR p.status = $4)
            AND ($5::boolean IS NULL OR p.is_advance = $5)
            AND ($6::text IS NULL OR p.customer_id = ANY(string_to_array($6::text, ',')::uuid[]))
            AND ($7::text IS NULL OR p.payment_date >= $7::date)
            AND ($8::text IS NULL OR p.payment_date <= $8::date)";
        let connection = db::default_connection()?;
        let count_sql = format!(
            "SELECT COUNT(*) FROM payments p
             JOIN customers c ON c.id = p.customer_id {where_sql}"
        );
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(customer_id)
            .bind(invoice_id)
            .bind(pattern.clone())
            .bind(status_value.clone())
            .bind(is_advance)
            .bind(customer_ids.clone())
            .bind(date_from.clone())
            .bind(date_to.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let data_sql = format!(
            "SELECT p.id, p.payment_number, p.customer_id, c.legal_name,
                p.amount, p.balance_amount, pm.name, p.status, p.source, p.is_advance,
                p.reference_number, p.notes, p.created_by_name, p.voucher_path,
                to_char(p.payment_date, 'YYYY-MM-DD') AS payment_date,
                to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                inv_i.invoice_number, inv.invoice_count
             FROM payments p
             JOIN customers c ON c.id = p.customer_id
             LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
             LEFT JOIN LATERAL (
                SELECT COUNT(DISTINCT x.invoice_id)::bigint AS invoice_count,
                    CASE WHEN COUNT(DISTINCT x.invoice_id) = 1
                        THEN MIN(x.invoice_id::text)::uuid ELSE NULL END AS single_invoice_id
                FROM (
                    SELECT pt.invoice_id FROM payment_targets pt WHERE pt.payment_id = p.id
                    UNION ALL
                    SELECT pa.invoice_id FROM payment_allocations pa WHERE pa.payment_id = p.id
                    UNION ALL
                    SELECT p.target_invoice_id WHERE p.target_invoice_id IS NOT NULL
                        AND NOT EXISTS (SELECT 1 FROM payment_targets pt2 WHERE pt2.payment_id = p.id)
                        AND NOT EXISTS (SELECT 1 FROM payment_allocations pa2 WHERE pa2.payment_id = p.id)
                ) x
             ) inv ON true
             LEFT JOIN invoices inv_i ON inv.single_invoice_id = inv_i.id
             {where_sql} ORDER BY {search_order}p.created_at DESC LIMIT $9 OFFSET $10"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            payment_number: String,
            customer_id: Uuid,
            legal_name: String,
            amount: Decimal,
            balance_amount: Decimal,
            name: Option<String>,
            status: String,
            source: String,
            is_advance: bool,
            reference_number: Option<String>,
            notes: Option<String>,
            created_by_name: Option<String>,
            voucher_path: Option<String>,
            payment_date: Option<String>,
            created_at: Option<String>,
            invoice_number: Option<String>,
            invoice_count: i64,
        }
        let offset = page * size;
        let rows: Vec<Row> = connection
            .query(AssertSqlSafe(data_sql))
            .bind(customer_id)
            .bind(invoice_id)
            .bind(pattern)
            .bind(status_value)
            .bind(is_advance)
            .bind(customer_ids)
            .bind(date_from)
            .bind(date_to)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let mut content = Vec::with_capacity(rows.len());
        for row in rows {
            let payment_splits = self.load_payment_splits(row.id).await?;
            content.push(PendingPaymentResponse {
                id: row.id,
                payment_number: row.payment_number,
                customer_id: row.customer_id,
                customer_name: row.legal_name,
                amount: to_f64(&row.amount),
                balance_amount: to_f64(&row.balance_amount),
                cash_amount: to_f64(&(row.amount.clone() - row.balance_amount.clone())),
                payment_method_name: row.name,
                status: row.status,
                source: row.source,
                is_advance: row.is_advance,
                payment_date: row.payment_date,
                created_at: row.created_at,
                invoice_number: row.invoice_number,
                invoice_count: row.invoice_count,
                reference_number: row.reference_number,
                notes: row.notes,
                voucher_url: row.voucher_path.map(|path| format!("/api/files/{path}")),
                created_by_name: row.created_by_name,
                payment_splits,
            });
        }
        Ok(PageResponse::new(content, total, size, page))
    }

    async fn load_payment_splits(&self, payment_id: Uuid) -> FinanceResult<Vec<PendingPaymentSplitResponse>> {
        #[derive(Debug, db::FromRow)]
        struct SplitRow {
            id: Uuid,
            payment_method_id: Option<Uuid>,
            payment_method_name: Option<String>,
            source: String,
            amount: Decimal,
            reference_number: Option<String>,
            voucher_path: Option<String>,
        }
        let rows: Vec<SplitRow> = db::default_connection()?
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
            .map(|row| PendingPaymentSplitResponse {
                id: row.id,
                payment_method_id: row.payment_method_id,
                payment_method_name: row.payment_method_name,
                source: row.source,
                amount: to_f64(&row.amount),
                reference_number: row.reference_number,
                voucher_url: row.voucher_path.map(|path| format!("/api/files/{path}")),
            })
            .collect())
    }

    pub async fn find_accounts_receivable_for_report(
        &self,
        customer_id: Option<Uuid>,
        overdue_only: bool,
        date_from: Option<String>,
        date_to: Option<String>,
    ) -> FinanceResult<Vec<AccountsReceivableRow>> {
        let date_column = if overdue_only { "i.due_date" } else { "i.issue_date" };
        let sql = format!(
            "SELECT c.id, c.legal_name, c.rif, c.credit_limit,
                COALESCE(sub.pending_balance, 0) AS pending_balance,
                GREATEST(c.credit_limit - COALESCE(sub.pending_balance, 0) + COALESCE(cb.total_balance, 0), 0) AS available,
                COALESCE(sub.age0_30, 0) AS age0_30,
                COALESCE(sub.age31_60, 0) AS age31_60,
                COALESCE(sub.age61_90, 0) AS age61_90,
                COALESCE(sub.age91_120, 0) AS age91_120,
                COALESCE(sub.age120_plus, 0) AS age120_plus
             FROM customers c
             LEFT JOIN customer_balances cb ON cb.customer_id = c.id
             LEFT JOIN (
                SELECT i.customer_id,
                    SUM(i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                        - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0)) AS pending_balance,
                    SUM(CASE WHEN (CURRENT_DATE - i.due_date) BETWEEN 0 AND 30
                        THEN i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                            - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0) ELSE 0 END) AS age0_30,
                    SUM(CASE WHEN (CURRENT_DATE - i.due_date) BETWEEN 31 AND 60
                        THEN i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                            - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0) ELSE 0 END) AS age31_60,
                    SUM(CASE WHEN (CURRENT_DATE - i.due_date) BETWEEN 61 AND 90
                        THEN i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                            - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0) ELSE 0 END) AS age61_90,
                    SUM(CASE WHEN (CURRENT_DATE - i.due_date) BETWEEN 91 AND 120
                        THEN i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                            - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0) ELSE 0 END) AS age91_120,
                    SUM(CASE WHEN (CURRENT_DATE - i.due_date) >= 121
                        THEN i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0)
                            - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0) ELSE 0 END) AS age120_plus
                FROM invoices i
                LEFT JOIN (SELECT pa.invoice_id, SUM(pa.allocated_amount) AS total_paid FROM payment_allocations pa JOIN payments pay ON pay.id = pa.payment_id AND pay.status NOT IN ('CANCELLED', 'REJECTED') GROUP BY pa.invoice_id) pa ON i.id = pa.invoice_id
                LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_credit FROM credit_notes GROUP BY invoice_id) cn ON i.id = cn.invoice_id
                LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_debit FROM debit_notes GROUP BY invoice_id) dn ON i.id = dn.invoice_id
                WHERE i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID') AND i.status <> 'FULLY_RETURNED'
                  AND ($1::date IS NULL OR {date_column} >= $1::date)
                  AND ($2::date IS NULL OR {date_column} <= $2::date)
                GROUP BY i.customer_id
             ) sub ON sub.customer_id = c.id
             WHERE ($3::uuid IS NULL OR c.id = $3)
               AND ($3::uuid IS NOT NULL OR $4::boolean = false OR COALESCE(sub.pending_balance, 0) > 0)
             ORDER BY COALESCE(sub.pending_balance, 0) DESC, c.legal_name ASC"
        );
        #[derive(Debug, db::FromRow)]
        struct Row {
            id: Uuid,
            legal_name: String,
            rif: String,
            credit_limit: Decimal,
            pending_balance: Decimal,
            available: Decimal,
            age0_30: Decimal,
            age31_60: Decimal,
            age61_90: Decimal,
            age91_120: Decimal,
            age120_plus: Decimal,
        }
        let rows: Vec<Row> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(date_from)
            .bind(date_to)
            .bind(customer_id)
            .bind(overdue_only)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| AccountsReceivableRow {
                customer_id: row.id,
                customer_name: row.legal_name,
                rif: row.rif,
                credit_limit: row.credit_limit,
                pending_balance: row.pending_balance,
                available_credit: row.available,
                age0_30: row.age0_30,
                age31_60: row.age31_60,
                age61_90: row.age61_90,
                age91_120: row.age91_120,
                age120_plus: row.age120_plus,
            })
            .collect())
    }
}

fn safe_date_filter(value: Option<&str>) -> Option<String> {
    let trimmed = value?.trim();
    (trimmed.len() == 10 && trimmed.chars().all(|c| c.is_ascii_digit() || c == '-')).then(|| trimmed.to_string())
}

fn customer_invoice_filter_conditions(
    statuses: Option<&[String]>,
    payment_type: Option<&str>,
    due_status: Option<&str>,
    return_status: Option<&[String]>,
    date_from: Option<&str>,
    date_to: Option<&str>,
) -> Vec<String> {
    let mut conditions = Vec::new();
    let status_conditions = customer_invoice_status_conditions(statuses);
    if !status_conditions.is_empty() {
        conditions.push(format!("({})", status_conditions.join(" OR ")));
    }
    if let Some(payment_type) = payment_type.filter(|value| !value.trim().is_empty()) {
        let normalized = payment_type.trim().to_uppercase();
        if matches!(normalized.as_str(), "CASH" | "CREDIT") {
            conditions.push(format!("LOWER(i.payment_type) = LOWER('{normalized}')"));
        }
    }
    if let Some(due_status) = due_status.filter(|value| !value.trim().is_empty()) {
        match due_status.trim().to_uppercase().as_str() {
            "OVERDUE" => conditions.push(
                "i.due_date < CURRENT_DATE AND i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')"
                    .to_string(),
            ),
            "CURRENT" => conditions.push(
                "(i.due_date IS NULL OR i.due_date >= CURRENT_DATE) AND i.status IN ('DRAFT', 'PENDING_PAYMENT', 'PARTIALLY_PAID')"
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
            "PARTIAL" => Some("partial"),
            "FULL" => Some("full"),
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
        conditions.push(format!("LOWER(COALESCE(i.return_status, 'NONE')) IN ({list})"));
    }
    if let Some(date_from) = safe_date_filter(date_from) {
        conditions.push(format!("i.created_at >= '{date_from}'::date"));
    }
    if let Some(date_to) = safe_date_filter(date_to) {
        conditions.push(format!("i.created_at < ('{date_to}'::date + INTERVAL '1 day')"));
    }
    conditions
}

fn customer_invoice_status_conditions(statuses: Option<&[String]>) -> Vec<String> {
    const BALANCE: &str = "(i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0) - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0))";
    const OUTSTANDING: &str = "i.status NOT IN ('CANCELLED', 'DRAFT', 'PAID', 'FULLY_RETURNED')";
    statuses
        .unwrap_or(&[])
        .iter()
        .filter_map(|status| match status.to_uppercase().as_str() {
            "PENDING" => Some(format!("i.status = 'PENDING_PAYMENT' AND {BALANCE} > 0")),
            "PARTIAL" => Some(format!(
                "i.status IN ('PARTIALLY_PAID', 'PENDING_PAYMENT') AND {BALANCE} > 0 AND {BALANCE} < i.subtotal"
            )),
            "PAID" => Some("i.status = 'PAID'".to_string()),
            "RETURNED" => Some("i.status = 'FULLY_RETURNED'".to_string()),
            "PARTIAL_RETURN" => Some("i.return_status = 'PARTIAL'".to_string()),
            "CANCELLED" => Some("i.status = 'CANCELLED'".to_string()),
            "OVERDUE" => Some(format!("{OUTSTANDING} AND i.due_date < CURRENT_DATE AND {BALANCE} > 0")),
            "CURRENT" => Some(format!(
                "{OUTSTANDING} AND i.due_date >= CURRENT_DATE AND {BALANCE} > 0"
            )),
            _ => None,
        })
        .collect()
}

fn customer_invoice_order(sort: Option<&str>, prefix: &str) -> String {
    if let Some(value) = sort.filter(|value| !value.trim().is_empty()) {
        let parts: Vec<&str> = value.split(',').collect();
        let field = parts.first().copied().unwrap_or("invoiceDate");
        let direction = parts.get(1).copied().unwrap_or("desc");
        let column = match field {
            "invoiceNumber" => "invoice_number",
            "invoiceDate" => "created_at",
            "dueDate" => "due_date",
            "status" => "status",
            "total" => "total",
            "totalPaid" => "total_paid",
            "balance" => "balance",
            _ => "created_at",
        };
        let dir = if direction.eq_ignore_ascii_case("asc") {
            "ASC"
        } else {
            "DESC"
        };
        return format!("{prefix}.{column} {dir} NULLS LAST, {prefix}.id DESC");
    }
    format!("{prefix}.created_at DESC, {prefix}.id DESC")
}

fn customer_order(sort: Option<&str>) -> String {
    if let Some(value) = sort.filter(|value| !value.trim().is_empty()) {
        let parts: Vec<&str> = value.split(',').collect();
        let field = parts.first().copied().unwrap_or("totalDebt");
        let direction = parts.get(1).copied().unwrap_or("asc");
        let column = match field {
            "customerName" => "c.legal_name",
            "totalDebt" => "total_debt",
            "creditLimit" => "c.credit_limit",
            "availableCredit" => "available_credit",
            "pendingInvoicesCount" => "invoice_count",
            _ => "total_debt",
        };
        let dir = if direction.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        return format!("{column} {dir}");
    }
    "total_debt DESC".to_owned()
}
