use laravel::db;
use uuid::Uuid;

use crate::features::sales::quotes::reporting::application::dto::model::{
    quote_report_data::{QuoteDocumentData, QuoteDocumentHeader, QuoteDocumentLine},
    quote_report_query::QuoteReportFilter,
    quote_report_row::QuoteReportRow,
};
use crate::features::sales::quotes::reporting::application::ports::out::quote_query_gateway::QuoteQueryGateway;

pub struct PostgresQuoteReportQueryAdapter;
impl PostgresQuoteReportQueryAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, db::FromRow)]
struct HeaderDb {
    quote_number: String,
    customer_name: String,
    customer_rif: Option<String>,
    status: String,
    subtotal: String,
    notes: Option<String>,
    cancelled_reason: Option<String>,
    created_at: String,
}

#[derive(Debug, db::FromRow)]
struct LineDb {
    product_code: Option<String>,
    product_name: String,
    quantity: String,
    unit_price: String,
    line_total: String,
}

#[derive(Debug, db::FromRow)]
struct RowDb {
    quote_number: String,
    customer_name: String,
    status: String,
    subtotal: String,
    created_at: String,
}

impl QuoteQueryGateway for PostgresQuoteReportQueryAdapter {
    async fn find_quote_document(&self, id: Uuid) -> laravel::Result<Option<QuoteDocumentData>> {
        let header: Option<HeaderDb> = db::query!(
            "SELECT quote_number, customer_name, customer_rif, status, subtotal::text AS subtotal, notes,
                    cancelled_reason, to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM quotes WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(header) = header else {
            return Ok(None);
        };
        let lines: Vec<LineDb> = db::query!(
            "SELECT product_code, product_name, quantity::text AS quantity, unit_price::text AS unit_price, line_total::text AS line_total
             FROM quote_lines WHERE quote_id = {id} ORDER BY product_name"
        ).select_as().await?;
        Ok(Some(QuoteDocumentData {
            header: QuoteDocumentHeader {
                quote_number: header.quote_number,
                customer_name: header.customer_name,
                customer_rif: header.customer_rif,
                status: header.status,
                subtotal: header.subtotal,
                notes: header.notes,
                cancelled_reason: header.cancelled_reason,
                created_at: header.created_at,
            },
            lines: lines
                .into_iter()
                .map(|line| QuoteDocumentLine {
                    product_code: line.product_code,
                    product_name: line.product_name,
                    quantity: line.quantity,
                    unit_price: line.unit_price,
                    line_total: line.line_total,
                })
                .collect(),
        }))
    }

    async fn find_report_rows(&self, filter: &QuoteReportFilter) -> laravel::Result<Vec<QuoteReportRow>> {
        let date_from = filter.date_from.clone();
        let date_to = filter.date_to.clone();
        let customer_id = filter.customer_id;
        let status = filter.status.clone();
        let rows: Vec<RowDb> = db::query!(
            "SELECT q.quote_number, q.customer_name, q.status, q.subtotal::text AS subtotal,
                    to_char(q.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM quotes q
             WHERE ({date_from}::text IS NULL OR q.created_at >= {date_from}::date)
               AND ({date_to}::text IS NULL OR q.created_at < ({date_to}::date + INTERVAL '1 day'))
               AND ({customer_id}::uuid IS NULL OR q.customer_id = {customer_id}::uuid)
               AND ({status}::text IS NULL OR q.status = {status})
             ORDER BY q.created_at DESC LIMIT 2000"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| QuoteReportRow {
                quote_number: row.quote_number,
                customer_name: row.customer_name,
                status: row.status,
                subtotal: row.subtotal,
                created_at: row.created_at,
            })
            .collect())
    }
}
