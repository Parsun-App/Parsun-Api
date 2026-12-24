use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::partners::customers::balance::reporting::application::ReportError;
use crate::features::partners::customers::balance::reporting::application::dto::query::balance_movement_report_query::BalanceMovementReportQuery;
use crate::features::partners::customers::balance::reporting::application::dto::response::balance_movement_report_response::BalanceMovementReportResponse;
use crate::features::partners::customers::balance::reporting::application::ports::out::balance_movement_report_repository_port::BalanceMovementReportRepositoryPort;

#[derive(Debug, Clone, db::FromRow)]
struct BalanceMovementReportRow {
    customer_name: String,
    kind: String,
    amount: f64,
    number: Option<String>,
    reference_number: Option<String>,
    created_at: Option<String>,
}

#[derive(Clone, Default)]
pub struct BalanceMovementReportRepositoryAdapter;

impl BalanceMovementReportRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

fn join_kinds(kinds: &[String]) -> Option<String> {
    (!kinds.is_empty()).then(|| kinds.join(","))
}

fn contains_pattern(value: &Option<String>) -> Option<String> {
    value.as_ref().map(|raw| format!("%{}%", raw.trim()))
}

impl BalanceMovementReportRepositoryPort for BalanceMovementReportRepositoryAdapter {
    async fn find_all(
        &self,
        query: &BalanceMovementReportQuery,
    ) -> Result<Vec<BalanceMovementReportResponse>, ReportError> {
        let sql = r#"WITH movements AS (
            SELECT i.id AS id,
                   i.customer_id AS customer_id,
                   c.legal_name AS customer_name,
                   'INVOICES'::text AS kind,
                   i.subtotal AS amount,
                   i.invoice_number AS number,
                   CASE i.status
                       WHEN 'DRAFT' THEN 'Borrador'
                       WHEN 'PAID' THEN 'Pagada'
                       WHEN 'PENDING_PAYMENT' THEN 'Pendiente de Pago'
                       WHEN 'PARTIALLY_PAID' THEN 'Parcialmente Pagada'
                       WHEN 'FULLY_RETURNED' THEN 'Totalmente Devuelta'
                       WHEN 'CANCELLED' THEN 'Cancelada'
                       ELSE ''
                   END AS reference_number,
                   i.created_at AS created_at
            FROM invoices i
            JOIN customers c ON c.id = i.customer_id
            WHERE i.status NOT IN ('DRAFT', 'CANCELLED')
            UNION ALL
            SELECT p.id,
                   p.customer_id,
                   c.legal_name,
                   'PAYMENTS'::text,
                   -ABS(p.amount),
                   p.payment_number,
                   inv.invoice_number,
                   p.created_at
            FROM payments p
            JOIN customers c ON c.id = p.customer_id
            LEFT JOIN LATERAL (
                SELECT i.invoice_number
                FROM invoices i
                WHERE i.id = p.target_invoice_id
                   OR i.id IN (SELECT pa.invoice_id FROM payment_allocations pa WHERE pa.payment_id = p.id)
                   OR i.id IN (SELECT pt.invoice_id FROM payment_targets pt WHERE pt.payment_id = p.id)
                ORDER BY CASE WHEN i.id = p.target_invoice_id THEN 0 ELSE 1 END
                LIMIT 1
            ) inv ON TRUE
            WHERE p.status = 'APPLIED'
            UNION ALL
            SELECT cn.id,
                   cn.customer_id,
                   c.legal_name,
                   'CREDIT_NOTE'::text,
                   -ABS(cn.amount),
                   cn.note_number,
                   i.invoice_number,
                   cn.created_at
            FROM credit_notes cn
            JOIN customers c ON c.id = cn.customer_id
            LEFT JOIN invoices i ON i.id = cn.invoice_id
            UNION ALL
            SELECT dn.id,
                   dn.customer_id,
                   c.legal_name,
                   'DEBIT_NOTE'::text,
                   ABS(dn.amount),
                   dn.note_number,
                   i.invoice_number,
                   dn.created_at
            FROM debit_notes dn
            JOIN customers c ON c.id = dn.customer_id
            LEFT JOIN invoices i ON i.id = dn.invoice_id
            UNION ALL
            SELECT r.id,
                   r.customer_id,
                   c.legal_name,
                   'RETURNS'::text,
                   -ABS(r.total),
                   r.return_number,
                   i.invoice_number,
                   r.created_at
            FROM returns r
            JOIN customers c ON c.id = r.customer_id
            LEFT JOIN invoices i ON i.id = r.invoice_id
            UNION ALL
            SELECT bt.id,
                   bt.customer_id,
                   c.legal_name,
                   bt.type,
                   bt.amount,
                   bt.number,
                   bt.reference_number,
                   bt.created_at
            FROM balance_transactions bt
            JOIN customers c ON c.id = bt.customer_id
            WHERE bt.type IN ('ADVANCED', 'REFUND', 'MANUAL')
        )
        SELECT m.customer_name,
               m.kind,
               m.amount::float8 AS amount,
               m.number,
               m.reference_number,
               to_char(m.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at
        FROM movements m
        WHERE ($1::uuid IS NULL OR m.customer_id = $1)
          AND ($2::date IS NULL OR m.created_at >= ($2::text)::date)
          AND ($3::date IS NULL OR m.created_at < (($3::text)::date + INTERVAL '1 day'))
          AND ($4::text IS NULL OR m.kind = ANY(string_to_array($4::text, ',')))
          AND ($5::text IS NULL OR COALESCE(m.number, '') ILIKE $5)
          AND ($6::text IS NULL OR COALESCE(m.reference_number, '') ILIKE $6)
          AND ($7::float8 IS NULL OR ABS(ABS(m.amount::float8) - $7) < 0.005)
        ORDER BY m.created_at DESC, COALESCE(m.number, '') ASC"#;
        let connection = db::default_connection()?;
        let rows: Vec<BalanceMovementReportRow> = connection
            .query(AssertSqlSafe(sql.to_owned()))
            .bind(query.customer_id)
            .bind(query.date_from.clone())
            .bind(query.date_to.clone())
            .bind(join_kinds(&query.kinds))
            .bind(contains_pattern(&query.number))
            .bind(contains_pattern(&query.reference))
            .bind(query.amount)
            .select_as()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| BalanceMovementReportResponse {
                customer_name: row.customer_name,
                kind: row.kind,
                amount: row.amount,
                number: row.number,
                reference_number: row.reference_number,
                created_at: row.created_at,
            })
            .collect())
    }
}
