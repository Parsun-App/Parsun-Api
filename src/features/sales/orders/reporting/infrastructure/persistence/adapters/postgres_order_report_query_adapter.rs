use laravel::db;
use uuid::Uuid;

use crate::features::sales::orders::reporting::application::dto::model::{
    order_report_data::{OrderDocumentData, OrderDocumentHeader, OrderDocumentLine},
    order_report_query::OrderReportFilter,
    order_report_row::OrderReportRow,
};
use crate::features::sales::orders::reporting::application::ports::out::order_query_gateway::OrderQueryGateway;

pub struct PostgresOrderReportQueryAdapter;
impl PostgresOrderReportQueryAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, db::FromRow)]
struct HeaderDb {
    order_number: String,
    customer_name: String,
    customer_rif: Option<String>,
    status: String,
    subtotal: String,
    notes: Option<String>,
    invoice_number: Option<String>,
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
    order_number: String,
    customer_name: String,
    status: String,
    subtotal: String,
    created_at: String,
}

impl OrderQueryGateway for PostgresOrderReportQueryAdapter {
    async fn find_order_document(&self, id: Uuid) -> laravel::Result<Option<OrderDocumentData>> {
        let header: Option<HeaderDb> = db::query!(
            "SELECT order_number, customer_name, customer_rif, status, subtotal::text AS subtotal, notes,
                    invoice_number, cancelled_reason, to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM orders WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(header) = header else {
            return Ok(None);
        };
        let lines: Vec<LineDb> = db::query!(
            "SELECT product_code, product_name, quantity::text AS quantity, unit_price::text AS unit_price, line_total::text AS line_total
             FROM order_lines WHERE order_id = {id} ORDER BY product_name"
        ).select_as().await?;
        Ok(Some(OrderDocumentData {
            header: OrderDocumentHeader {
                order_number: header.order_number,
                customer_name: header.customer_name,
                customer_rif: header.customer_rif,
                status: header.status,
                subtotal: header.subtotal,
                notes: header.notes,
                invoice_number: header.invoice_number,
                cancelled_reason: header.cancelled_reason,
                created_at: header.created_at,
            },
            lines: lines
                .into_iter()
                .map(|line| OrderDocumentLine {
                    product_code: line.product_code,
                    product_name: line.product_name,
                    quantity: line.quantity,
                    unit_price: line.unit_price,
                    line_total: line.line_total,
                })
                .collect(),
        }))
    }

    async fn find_report_rows(&self, filter: &OrderReportFilter) -> laravel::Result<Vec<OrderReportRow>> {
        let date_from = filter.date_from.clone();
        let date_to = filter.date_to.clone();
        let customer_id = filter.customer_id;
        let status = filter.status.clone();
        let rows: Vec<RowDb> = db::query!(
            "SELECT o.order_number, o.customer_name, o.status, o.subtotal::text AS subtotal,
                    to_char(o.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM orders o
             WHERE ({date_from}::text IS NULL OR o.created_at >= {date_from}::date)
               AND ({date_to}::text IS NULL OR o.created_at < ({date_to}::date + INTERVAL '1 day'))
               AND ({customer_id}::uuid IS NULL OR o.customer_id = {customer_id}::uuid)
               AND ({status}::text IS NULL OR o.status = {status})
             ORDER BY o.created_at DESC LIMIT 2000"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| OrderReportRow {
                order_number: row.order_number,
                customer_name: row.customer_name,
                status: row.status,
                subtotal: row.subtotal,
                created_at: row.created_at,
            })
            .collect())
    }
}
