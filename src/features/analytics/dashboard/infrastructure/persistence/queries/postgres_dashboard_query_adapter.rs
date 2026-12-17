use std::collections::HashMap;

use laravel::db::{self, AssertSqlSafe};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::features::analytics::dashboard::application::dto::response::dashboard_summary_response::DashboardSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::invoice_due_response::InvoiceDueResponse;
use crate::features::analytics::dashboard::application::dto::response::monthly_sales_response::MonthlySalesResponse;
use crate::features::analytics::dashboard::application::dto::response::profit_summary_response::ProfitSummaryResponse;
use crate::features::analytics::dashboard::application::dto::response::purchase_due_response::PurchaseDueResponse;
use crate::features::analytics::dashboard::application::dto::response::top_item_response::TopItemResponse;
use crate::features::analytics::dashboard::application::ports::out::dashboard_query_gateway::DashboardQueryGateway;

#[derive(Debug, Clone, Default)]
pub struct PostgresDashboardQueryAdapter;

fn normalize_period(period: Option<&str>) -> String {
    let normalized = period
        .map(|value| value.trim().to_ascii_uppercase())
        .unwrap_or_else(|| "MONTH".into());
    if matches!(normalized.as_str(), "DAY" | "WEEK" | "MONTH" | "YEAR") {
        normalized
    } else {
        "MONTH".into()
    }
}

fn bucket_expression(period: &str) -> &'static str {
    match period {
        "DAY" => "to_char(created_at, 'YYYY-MM-DD')",
        "WEEK" => "to_char(created_at, 'YYYY-MM') || '-W' || LEAST(CEIL(EXTRACT(DAY FROM created_at) / 7), 4)::int::text",
        "YEAR" => "to_char(created_at, 'YYYY')",
        _ => "to_char(created_at, 'YYYY-MM')",
    }
}

fn trend_window(period: &str) -> (&'static str, &'static str) {
    match period {
        "DAY" => (
            "date_trunc('week', CURRENT_DATE)",
            "date_trunc('week', CURRENT_DATE) + interval '7 days'",
        ),
        "WEEK" => (
            "date_trunc('month', CURRENT_DATE)",
            "date_trunc('month', CURRENT_DATE) + interval '1 month'",
        ),
        "YEAR" => (
            "date_trunc('year', CURRENT_DATE) - interval '1 year'",
            "date_trunc('year', CURRENT_DATE) + interval '1 year'",
        ),
        _ => (
            "date_trunc('month', CURRENT_DATE) - interval '11 months'",
            "date_trunc('month', CURRENT_DATE) + interval '1 month'",
        ),
    }
}

fn profit_window(period: &str) -> (&'static str, &'static str) {
    match period {
        "DAY" => ("CURRENT_DATE", "CURRENT_DATE + interval '1 day'"),
        "WEEK" => (
            "date_trunc('week', CURRENT_DATE)::date",
            "date_trunc('week', CURRENT_DATE)::date + interval '7 days'",
        ),
        "YEAR" => (
            "date_trunc('year', CURRENT_DATE)::date",
            "date_trunc('year', CURRENT_DATE)::date + interval '1 year'",
        ),
        _ => (
            "date_trunc('month', CURRENT_DATE)::date",
            "date_trunc('month', CURRENT_DATE)::date + interval '1 month'",
        ),
    }
}

impl PostgresDashboardQueryAdapter {
    pub fn new() -> Self { Self }

    async fn sum_billing(start: &str, end: &str) -> laravel::Result<f64> {
        let sql = format!(
            "SELECT COALESCE(SUM(delta), 0)::float8 FROM (
                SELECT i.subtotal AS delta FROM invoices i
                 WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
                   AND i.created_at >= {start} AND i.created_at < {end}
                UNION ALL
                SELECT -cn.amount FROM credit_notes cn
                 WHERE cn.created_at >= {start} AND cn.created_at < {end}
                UNION ALL
                SELECT -r.total FROM returns r
                 WHERE r.created_at >= {start} AND r.created_at < {end}
                UNION ALL
                SELECT dn.amount FROM debit_notes dn
                 WHERE dn.created_at >= {start} AND dn.created_at < {end}
             ) t"
        );
        let total: Option<f64> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .scalar::<f64>()
            .await?;
        Ok(total.unwrap_or(0.0))
    }

    async fn sum_expenses(start: &str, end: &str) -> laravel::Result<f64> {
        let sql = format!(
            "SELECT COALESCE(SUM(delta), 0)::float8 FROM (
                SELECT p.subtotal AS delta FROM purchases p
                 WHERE p.status NOT IN ('CANCELLED', 'DRAFT', 'MANUFACTURING', 'SENT', 'RECEIVING')
                   AND p.created_at >= {start} AND p.created_at < {end}
                UNION ALL
                SELECT -pr.total FROM purchase_returns pr
                 WHERE pr.created_at >= {start} AND pr.created_at < {end}
                UNION ALL
                SELECT -pcn.amount FROM purchase_credit_notes pcn
                 WHERE pcn.created_at >= {start} AND pcn.created_at < {end}
                UNION ALL
                SELECT pdn.amount FROM purchase_debit_notes pdn
                 WHERE pdn.created_at >= {start} AND pdn.created_at < {end}
             ) t"
        );
        let total: Option<f64> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .scalar::<f64>()
            .await?;
        Ok(total.unwrap_or(0.0))
    }

    async fn count_outstanding_invoices(comparator: &str) -> laravel::Result<i64> {
        let sql = format!(
            "SELECT COUNT(*) FROM (
                SELECT i.id,
                       (i.subtotal - COALESCE(i.returned_total, 0)
                        - COALESCE(pa.total_paid, 0) - COALESCE(cn.total_credit, 0)
                        + COALESCE(dn.total_debit, 0)) AS balance
                FROM invoices i
                LEFT JOIN (SELECT invoice_id, SUM(allocated_amount) AS total_paid FROM payment_allocations GROUP BY invoice_id) pa ON pa.invoice_id = i.id
                LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_credit FROM credit_notes GROUP BY invoice_id) cn ON cn.invoice_id = i.id
                LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_debit FROM debit_notes GROUP BY invoice_id) dn ON dn.invoice_id = i.id
                WHERE i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')
                  AND i.due_date {comparator} CURRENT_DATE
             ) t WHERE t.balance > 0"
        );
        let count: Option<i64> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .scalar::<i64>()
            .await?;
        Ok(count.unwrap_or(0))
    }

    async fn bucket_list(period: &str) -> laravel::Result<Vec<String>> {
        match period {
            "DAY" => {
                db::query!(
                    "SELECT to_char(d, 'YYYY-MM-DD') AS bucket
                     FROM generate_series(date_trunc('week', CURRENT_DATE)::date,
                                          date_trunc('week', CURRENT_DATE)::date + 6,
                                          interval '1 day') AS d
                     ORDER BY d"
                )
                .select_as::<String>()
                .await
            }
            "WEEK" => {
                db::query!(
                    "SELECT to_char(CURRENT_DATE, 'YYYY-MM') || '-W' || w::text AS bucket
                     FROM generate_series(1, 4) AS w ORDER BY w"
                )
                .select_as::<String>()
                .await
            }
            "YEAR" => {
                db::query!(
                    "SELECT y::text AS bucket FROM (
                        SELECT DISTINCT EXTRACT(YEAR FROM created_at)::int AS y
                        FROM invoices WHERE status NOT IN ('CANCELLED', 'DRAFT')
                        UNION SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int
                        UNION SELECT EXTRACT(YEAR FROM CURRENT_DATE)::int - 1
                     ) t ORDER BY y"
                )
                .select_as::<String>()
                .await
            }
            _ => {
                db::query!(
                    "SELECT to_char(m, 'YYYY-MM') AS bucket
                     FROM generate_series(date_trunc('month', CURRENT_DATE) - interval '11 months',
                                          date_trunc('month', CURRENT_DATE),
                                          interval '1 month') AS m
                     ORDER BY m"
                )
                .select_as::<String>()
                .await
            }
        }
    }

    async fn sales_trend(period: Option<&str>) -> laravel::Result<Vec<MonthlySalesResponse>> {
        let normalized = normalize_period(period);
        let buckets = Self::bucket_list(&normalized).await?;
        let (start, end) = trend_window(&normalized);
        let expression = bucket_expression(&normalized);
        let sql = format!(
            "SELECT bucket, COALESCE(SUM(delta), 0)::float8 AS total FROM (
                SELECT {expression} AS bucket, i.subtotal AS delta FROM invoices i
                 WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
                   AND i.created_at >= {start} AND i.created_at < {end}
                UNION ALL
                SELECT {expression}, -cn.amount FROM credit_notes cn
                 WHERE cn.created_at >= {start} AND cn.created_at < {end}
                UNION ALL
                SELECT {expression}, -r.total FROM returns r
                 WHERE r.created_at >= {start} AND r.created_at < {end}
                UNION ALL
                SELECT {expression}, dn.amount FROM debit_notes dn
                 WHERE dn.created_at >= {start} AND dn.created_at < {end}
             ) t GROUP BY bucket"
        );
        #[derive(Debug, db::FromRow)]
        struct BucketTotal {
            bucket: String,
            total: f64,
        }
        let rows: Vec<BucketTotal> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .select_as()
            .await?;
        let totals: HashMap<String, f64> = rows.into_iter().map(|row| (row.bucket, row.total)).collect();
        Ok(buckets
            .into_iter()
            .map(|bucket| MonthlySalesResponse {
                total: totals.get(&bucket).copied().unwrap_or(0.0),
                month: bucket,
            })
            .collect())
    }
}

impl DashboardQueryGateway for PostgresDashboardQueryAdapter {
    async fn get_summary(&self) -> laravel::Result<DashboardSummaryResponse> {
        let monthly_sales = Self::sum_billing(
            "date_trunc('month', CURRENT_DATE)",
            "date_trunc('month', CURRENT_DATE) + interval '1 month'",
        )
        .await?;
        let monthly_expenses = Self::sum_expenses(
            "date_trunc('month', CURRENT_DATE)",
            "date_trunc('month', CURRENT_DATE) + interval '1 month'",
        )
        .await?;
        let pending_orders: i64 = db::query!(
            "SELECT COUNT(*) FROM orders WHERE status IN ('PENDING', 'CONFIRMED')"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        let pending_invoices = Self::count_outstanding_invoices(">=").await?;
        let overdue_invoices = Self::count_outstanding_invoices("<").await?;
        let overdue_receivables: f64 = db::query!(
            "SELECT COALESCE(SUM(balance), 0)::float8 FROM (
                SELECT (i.subtotal - COALESCE(i.returned_total, 0)
                        - COALESCE(pa.total_paid, 0) - COALESCE(cn.total_credit, 0)
                        + COALESCE(dn.total_debit, 0)) AS balance
                FROM invoices i
                LEFT JOIN (SELECT invoice_id, SUM(allocated_amount) AS total_paid FROM payment_allocations GROUP BY invoice_id) pa ON pa.invoice_id = i.id
                LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_credit FROM credit_notes GROUP BY invoice_id) cn ON cn.invoice_id = i.id
                LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_debit FROM debit_notes GROUP BY invoice_id) dn ON dn.invoice_id = i.id
                WHERE i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')
                  AND i.due_date < CURRENT_DATE
            ) t WHERE t.balance > 0"
        )
        .scalar::<f64>()
        .await?
        .unwrap_or(0.0);
        let low_stock_products: i64 = db::query!(
            "SELECT COUNT(DISTINCT ws.product_id) FROM warehouse_stock ws
             WHERE ws.quantity <= 5 AND ws.quantity > 0"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        Ok(DashboardSummaryResponse {
            monthly_sales,
            monthly_expenses,
            monthly_profit: monthly_sales - monthly_expenses,
            pending_orders,
            pending_invoices,
            overdue_invoices,
            overdue_receivables,
            low_stock_products,
        })
    }

    async fn get_monthly_sales(&self) -> laravel::Result<Vec<MonthlySalesResponse>> {
        Self::sales_trend(Some("MONTH")).await
    }

    async fn get_sales_trend(&self, period: &str) -> laravel::Result<Vec<MonthlySalesResponse>> {
        Self::sales_trend(Some(period)).await
    }

    async fn get_profit_summary(&self, period: &str) -> laravel::Result<ProfitSummaryResponse> {
        let normalized = normalize_period(Some(period));
        let (start, end) = profit_window(&normalized);
        let billing = Self::sum_billing(start, end).await?;
        let expenses = Self::sum_expenses(start, end).await?;
        Ok(ProfitSummaryResponse { billing, expenses, net: billing - expenses })
    }

    async fn get_top_products(&self, limit: i64) -> laravel::Result<Vec<TopItemResponse>> {
        let limit = limit.clamp(1, 100);
        #[derive(Debug, db::FromRow)]
        struct TopRow {
            id: String,
            name: String,
            total: f64,
        }
        let rows: Vec<TopRow> = db::query!(
            "SELECT p.id::text AS id, p.name AS name,
                    COALESCE(SUM(il.quantity * il.unit_price), 0)::float8 AS total
             FROM invoice_lines il
             JOIN invoices i ON i.id = il.invoice_id
             JOIN products p ON p.id = il.product_id
             WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
             GROUP BY p.id, p.name
             ORDER BY total DESC, p.name ASC
             LIMIT {limit}"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| TopItemResponse { id: row.id, name: row.name, total: row.total })
            .collect())
    }

    async fn get_top_customers(&self, limit: i64) -> laravel::Result<Vec<TopItemResponse>> {
        let limit = limit.clamp(1, 100);
        #[derive(Debug, db::FromRow)]
        struct TopRow {
            id: String,
            name: String,
            total: f64,
        }
        let rows: Vec<TopRow> = db::query!(
            "SELECT c.id::text AS id, c.legal_name AS name,
                    COALESCE(SUM(i.subtotal), 0)::float8 AS total
             FROM invoices i
             JOIN customers c ON c.id = i.customer_id
             WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
             GROUP BY c.id, c.legal_name
             ORDER BY total DESC, c.legal_name ASC
             LIMIT {limit}"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| TopItemResponse { id: row.id, name: row.name, total: row.total })
            .collect())
    }

    async fn get_recent_activity(&self) -> laravel::Result<Vec<Value>> {
        #[derive(Debug, db::FromRow)]
        struct ActivityRow {
            kind: String,
            id: Uuid,
            number: String,
            customer: String,
            amount: f64,
            created_at: String,
        }
        let rows: Vec<ActivityRow> = db::query!(
            "SELECT t.kind AS kind, t.id AS id, t.number AS number, t.customer AS customer,
                    t.amount AS amount,
                    to_char(t.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
             FROM (
                (SELECT 'invoice' AS kind, i.id, i.invoice_number AS number, c.legal_name AS customer,
                        i.subtotal::float8 AS amount, i.created_at
                 FROM invoices i JOIN customers c ON c.id = i.customer_id
                 ORDER BY i.created_at DESC LIMIT 5)
                UNION ALL
                (SELECT 'order' AS kind, o.id, o.order_number AS number, c.legal_name AS customer,
                        o.subtotal::float8 AS amount, o.created_at
                 FROM orders o JOIN customers c ON c.id = o.customer_id
                 ORDER BY o.created_at DESC LIMIT 5)
             ) t ORDER BY t.created_at DESC LIMIT 10"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                json!({
                    "type": row.kind,
                    "id": row.id,
                    "number": row.number,
                    "customer": row.customer,
                    "amount": row.amount,
                    "created_at": row.created_at,
                })
            })
            .collect())
    }

    async fn get_invoice_due_schedule(&self, scope: &str) -> laravel::Result<Vec<InvoiceDueResponse>> {
        let normalized = scope.trim().to_ascii_uppercase();
        let due_filter = match normalized.as_str() {
            "UPCOMING" => " AND i.due_date >= CURRENT_DATE ",
            "OVERDUE" => " AND i.due_date < CURRENT_DATE ",
            _ => "",
        };
        let balance = "(i.subtotal - COALESCE(i.returned_total, 0) - COALESCE(pa.total_paid, 0) - COALESCE(cn.total_credit, 0) + COALESCE(dn.total_debit, 0))";
        let sql = format!(
            "SELECT i.id AS invoice_id, i.invoice_number AS invoice_number,
                    c.id AS customer_id, c.legal_name AS customer_name,
                    to_char(i.due_date, 'YYYY-MM-DD') AS due_date,
                    ({balance})::float8 AS amount
             FROM invoices i
             JOIN customers c ON c.id = i.customer_id
             LEFT JOIN (SELECT invoice_id, SUM(allocated_amount) AS total_paid FROM payment_allocations GROUP BY invoice_id) pa ON pa.invoice_id = i.id
             LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_credit FROM credit_notes GROUP BY invoice_id) cn ON cn.invoice_id = i.id
             LEFT JOIN (SELECT invoice_id, SUM(amount) AS total_debit FROM debit_notes GROUP BY invoice_id) dn ON dn.invoice_id = i.id
             WHERE i.status IN ('PENDING_PAYMENT', 'PARTIALLY_PAID')
               AND {balance} > 0
               {due_filter}
             ORDER BY i.due_date ASC, c.legal_name ASC, i.invoice_number ASC
             LIMIT 10"
        );
        #[derive(Debug, db::FromRow)]
        struct DueRow {
            invoice_id: Uuid,
            invoice_number: String,
            customer_id: Uuid,
            customer_name: String,
            due_date: String,
            amount: f64,
        }
        let rows: Vec<DueRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| InvoiceDueResponse {
                invoice_id: row.invoice_id,
                invoice_number: row.invoice_number,
                customer_id: row.customer_id,
                customer_name: row.customer_name,
                due_date: row.due_date,
                amount: row.amount,
            })
            .collect())
    }

    async fn get_purchase_due_schedule(&self, scope: &str) -> laravel::Result<Vec<PurchaseDueResponse>> {
        let normalized = scope.trim().to_ascii_uppercase();
        let due_filter = match normalized.as_str() {
            "UPCOMING" => " AND p.due_date >= CURRENT_DATE ",
            "OVERDUE" => " AND p.due_date < CURRENT_DATE ",
            _ => "",
        };
        let balance = "(p.subtotal - COALESCE(p.returned_total, 0) - COALESCE(pa.paid, 0))";
        let sql = format!(
            "SELECT p.id AS purchase_id, p.purchase_number AS purchase_number,
                    s.id AS supplier_id, s.legal_name AS supplier_name,
                    to_char(p.due_date, 'YYYY-MM-DD') AS due_date,
                    ({balance})::float8 AS amount
             FROM purchases p
             JOIN suppliers s ON s.id = p.supplier_id
             LEFT JOIN (SELECT purchase_id, SUM(allocated_amount) AS paid FROM supplier_payment_allocations GROUP BY purchase_id) pa ON pa.purchase_id = p.id
             WHERE p.status NOT IN ('DRAFT', 'MANUFACTURING', 'SENT', 'RECEIVING', 'CANCELLED', 'PAID', 'FULLY_RETURNED')
               AND {balance} > 0
               {due_filter}
             ORDER BY p.due_date ASC, s.legal_name ASC, p.purchase_number ASC
             LIMIT 10"
        );
        #[derive(Debug, db::FromRow)]
        struct DueRow {
            purchase_id: Uuid,
            purchase_number: String,
            supplier_id: Uuid,
            supplier_name: String,
            due_date: String,
            amount: f64,
        }
        let rows: Vec<DueRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| PurchaseDueResponse {
                purchase_id: row.purchase_id,
                purchase_number: row.purchase_number,
                supplier_id: row.supplier_id,
                supplier_name: row.supplier_name,
                due_date: row.due_date,
                amount: row.amount,
            })
            .collect())
    }
}
