use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::reporting::application::dto::model::{
    invoice_report_model::{InvoiceDocumentData, InvoiceDocumentHeader, InvoiceDocumentLine, InvoiceListRow},
    invoice_report_query::InvoiceReportFilter,
    sales_report_filter::{SalesReportFilter, TopProductsReportFilter},
    sales_report_row::{SalesReportRow, TopProductReportRow},
};
use crate::features::sales::invoices::reporting::application::ports::out::sales_report_query_gateway::SalesReportQueryGateway;

pub struct PostgresSalesReportQueryAdapter;

impl PostgresSalesReportQueryAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, db::FromRow)]
struct SalesRowDb {
    group_label: String,
    invoice_count: String,
    quantity: String,
    total: String,
}

#[derive(Debug, db::FromRow)]
struct TopProductRowDb {
    code: Option<String>,
    name: String,
    invoice_count: String,
    stock_quantity: String,
    quantity: String,
    returned_quantity: String,
    gross_total: String,
    returns: String,
}

#[derive(Debug, db::FromRow)]
struct InvoiceHeaderDb {
    invoice_number: String,
    order_number: Option<String>,
    customer_name: String,
    customer_rif: Option<String>,
    status: String,
    payment_type: Option<String>,
    subtotal: String,
    returned_total: String,
    notes: Option<String>,
    cancelled_reason: Option<String>,
    created_at: String,
}

#[derive(Debug, db::FromRow)]
struct InvoiceLineDb {
    product_code: Option<String>,
    product_name: String,
    quantity: String,
    unit_price: String,
    line_total: String,
}

#[derive(Debug, db::FromRow)]
struct InvoiceListRowDb {
    invoice_number: String,
    customer_name: String,
    status: String,
    total: String,
    created_at: String,
}

fn uuid_csv(ids: &Option<Vec<Uuid>>) -> Option<String> {
    ids.as_ref()
        .filter(|values| !values.is_empty())
        .map(|values| values.iter().map(Uuid::to_string).collect::<Vec<_>>().join(","))
}

impl SalesReportQueryGateway for PostgresSalesReportQueryAdapter {
    async fn find_sales_rows(&self, filter: &SalesReportFilter) -> laravel::Result<Vec<SalesReportRow>> {
        let date_from = filter.date_from.clone();
        let date_to = filter.date_to.clone();
        let customer_ids = uuid_csv(&filter.customer_ids);
        let limit = filter.limit.unwrap_or(50).clamp(1, 1000);
        let rows: Vec<SalesRowDb> = if filter.group_by.as_deref() == Some("product") {
            db::query!(
                "WITH filtered_lines AS (
                     SELECT il.product_code, il.product_name, il.invoice_id, il.quantity, il.line_total
                     FROM invoice_lines il
                     JOIN invoices i ON i.id = il.invoice_id
                     WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
                       AND ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                       AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
                       AND ({customer_ids}::text IS NULL OR i.customer_id = ANY(string_to_array({customer_ids}, ',')::uuid[]))
                 ),
                 ranked AS (
                     SELECT il.product_code, il.product_name,
                            COALESCE(SUM(il.quantity), 0) AS quantity_value,
                            COALESCE(SUM(il.line_total), 0) AS gross_total_value
                     FROM filtered_lines il
                     GROUP BY il.product_code, il.product_name
                     ORDER BY gross_total_value DESC, il.product_name ASC
                     LIMIT {limit}
                 ),
                 counts AS (
                     SELECT il.product_code, il.product_name,
                            COUNT(DISTINCT il.invoice_id)::text AS invoice_count
                     FROM filtered_lines il
                     GROUP BY il.product_code, il.product_name
                 )
                 SELECT CASE WHEN COALESCE(r.product_code, '') = '' THEN r.product_name
                             ELSE r.product_code || ' · ' || r.product_name END AS group_label,
                        COALESCE(c.invoice_count, '0') AS invoice_count,
                        r.quantity_value::text AS quantity,
                        r.gross_total_value::text AS total
                 FROM ranked r
                 LEFT JOIN counts c ON c.product_code IS NOT DISTINCT FROM r.product_code
                      AND c.product_name = r.product_name
                 ORDER BY r.gross_total_value DESC, r.product_name ASC"
            ).select_as::<SalesRowDb>().await?
        } else {
            db::query!(
                "WITH filtered AS (
                     SELECT i.id, i.customer_id, i.subtotal
                     FROM invoices i
                     WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
                       AND ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                       AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
                       AND ({customer_ids}::text IS NULL OR i.customer_id = ANY(string_to_array({customer_ids}, ',')::uuid[]))
                 ),
                 line_totals AS (
                     SELECT il.invoice_id, COALESCE(SUM(il.quantity), 0) AS quantity_value
                     FROM invoice_lines il
                     JOIN filtered f ON f.id = il.invoice_id
                     GROUP BY il.invoice_id
                 ),
                 sums AS (
                     SELECT f.customer_id, c.legal_name AS customer_name,
                            COALESCE(SUM(lt.quantity_value), 0) AS quantity_value,
                            COALESCE(SUM(f.subtotal), 0) AS gross_total_value
                     FROM filtered f
                     JOIN customers c ON c.id = f.customer_id
                     LEFT JOIN line_totals lt ON lt.invoice_id = f.id
                     GROUP BY f.customer_id, c.legal_name
                 ),
                 counts AS (
                     SELECT customer_id, COUNT(*)::text AS invoice_count
                     FROM filtered GROUP BY customer_id
                 )
                 SELECT s.customer_name AS group_label, c.invoice_count,
                        s.quantity_value::text AS quantity, s.gross_total_value::text AS total
                 FROM sums s
                 JOIN counts c ON c.customer_id = s.customer_id
                 ORDER BY s.gross_total_value DESC, s.customer_name ASC
                 LIMIT {limit}"
            ).select_as::<SalesRowDb>().await?
        };
        Ok(rows
            .into_iter()
            .map(|row| SalesReportRow {
                group_label: row.group_label,
                invoice_count: row.invoice_count,
                quantity: row.quantity,
                total: row.total,
            })
            .collect())
    }

    async fn find_top_product_rows(
        &self,
        filter: &TopProductsReportFilter,
    ) -> laravel::Result<Vec<TopProductReportRow>> {
        let date_from = filter.date_from.clone();
        let date_to = filter.date_to.clone();
        let category_ids = uuid_csv(&filter.category_ids);
        let limit = filter.limit.unwrap_or(50).clamp(1, 1000);
        let rows: Vec<TopProductRowDb> = db::query!(
            "WITH ranked AS (
                 SELECT il.product_id, p.code AS code, p.name AS name,
                        COUNT(DISTINCT i.id)::text AS invoice_count,
                        COALESCE(SUM(il.quantity), 0) AS quantity_value,
                        COALESCE(SUM(il.returned_quantity), 0) AS returned_value,
                        COALESCE(SUM(il.quantity * il.unit_price), 0) AS gross_total_value,
                        COALESCE(SUM(il.returned_quantity * il.unit_price), 0) AS returns_value
                 FROM invoice_lines il
                 JOIN invoices i ON i.id = il.invoice_id
                 JOIN products p ON p.id = il.product_id
                 WHERE i.status NOT IN ('CANCELLED', 'DRAFT')
                   AND ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                   AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
                   AND ({category_ids}::text IS NULL OR p.category_id = ANY(string_to_array({category_ids}, ',')::uuid[]))
                 GROUP BY il.product_id, p.code, p.name
                 ORDER BY gross_total_value DESC, p.name ASC
                 LIMIT {limit}
             ),
             stock AS (
                 SELECT ws.product_id, COALESCE(SUM(ws.quantity), 0) AS quantity_value
                 FROM warehouse_stock ws
                 WHERE ws.product_id IN (SELECT product_id FROM ranked)
                 GROUP BY ws.product_id
             )
             SELECT r.code, r.name, r.invoice_count,
                    COALESCE(s.quantity_value, 0)::text AS stock_quantity,
                    r.quantity_value::text AS quantity,
                    r.returned_value::text AS returned_quantity,
                    r.gross_total_value::text AS gross_total,
                    r.returns_value::text AS returns
             FROM ranked r
             LEFT JOIN stock s ON s.product_id = r.product_id
             ORDER BY r.gross_total_value DESC, r.name ASC"
        ).select_as::<TopProductRowDb>().await?;
        Ok(rows
            .into_iter()
            .map(|row| TopProductReportRow {
                code: row.code,
                name: row.name,
                invoice_count: row.invoice_count,
                stock_quantity: row.stock_quantity,
                quantity: row.quantity,
                returned_quantity: row.returned_quantity,
                gross_total: row.gross_total,
                returns: row.returns,
            })
            .collect())
    }

    async fn find_invoice_report_rows(&self, filter: &InvoiceReportFilter) -> laravel::Result<Vec<InvoiceListRow>> {
        let date_from = filter.date_from.clone();
        let date_to = filter.date_to.clone();
        let customer_id = filter.customer_id;
        let rows: Vec<InvoiceListRowDb> = db::query!(
            "SELECT i.invoice_number, i.customer_name, i.status,
                    (i.subtotal - COALESCE(i.returned_total, 0))::text AS total,
                    to_char(i.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM invoices i
             WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
               AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
               AND ({customer_id}::uuid IS NULL OR i.customer_id = {customer_id}::uuid)
             ORDER BY i.created_at DESC LIMIT 2000"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| InvoiceListRow {
                invoice_number: row.invoice_number,
                customer_name: row.customer_name,
                status: row.status,
                total: row.total,
                created_at: row.created_at,
            })
            .collect())
    }

    async fn find_invoice_document(&self, id: Uuid) -> laravel::Result<Option<InvoiceDocumentData>> {
        let header: Option<InvoiceHeaderDb> = db::query!(
            "SELECT invoice_number, order_number, customer_name, customer_rif, status, payment_type,
                    subtotal::text AS subtotal, returned_total::text AS returned_total, notes,
                    cancelled_reason, to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM invoices WHERE id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(header) = header else {
            return Ok(None);
        };
        let lines: Vec<InvoiceLineDb> = db::query!(
            "SELECT product_code, product_name, quantity::text AS quantity,
                    unit_price::text AS unit_price, line_total::text AS line_total
             FROM invoice_lines WHERE invoice_id = {id} ORDER BY id"
        )
        .select_as()
        .await?;
        Ok(Some(InvoiceDocumentData {
            header: InvoiceDocumentHeader {
                invoice_number: header.invoice_number,
                order_number: header.order_number,
                customer_name: header.customer_name,
                customer_rif: header.customer_rif,
                status: header.status,
                payment_type: header.payment_type,
                subtotal: header.subtotal,
                returned_total: header.returned_total,
                notes: header.notes,
                cancelled_reason: header.cancelled_reason,
                created_at: header.created_at,
            },
            lines: lines
                .into_iter()
                .map(|line| InvoiceDocumentLine {
                    product_code: line.product_code,
                    product_name: line.product_name,
                    quantity: line.quantity,
                    unit_price: line.unit_price,
                    line_total: line.line_total,
                })
                .collect(),
        }))
    }
}
