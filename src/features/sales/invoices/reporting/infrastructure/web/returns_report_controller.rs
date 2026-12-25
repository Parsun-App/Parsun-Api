use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::domain::exceptions::ReturnError;
use crate::features::sales::invoices::reporting::application::dto::model::return_report_model::{
    ReturnDocumentData, ReturnDocumentHeader, ReturnDocumentLine, ReturnListRow,
};
use crate::features::sales::invoices::reporting::application::dto::model::return_report_query::ReturnsReportQuery;
use crate::features::sales::invoices::reporting::infrastructure::pdf::return_pdf_generator::ReturnPdfGenerator;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

#[derive(Debug, db::FromRow)]
struct ReturnHeaderRow {
    return_number: String,
    invoice_number: Option<String>,
    customer_name: String,
    customer_rif: String,
    return_type: String,
    reason: String,
    total: f64,
    created_by_name: String,
    created_at: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnLineRow {
    product_code: Option<String>,
    product_name: String,
    quantity: f64,
    unit_price: f64,
    line_total: f64,
    warehouses: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct ReturnListRowDb {
    return_number: String,
    invoice_number: Option<String>,
    customer_name: String,
    return_type: String,
    total: f64,
    created_at: String,
}

pub async fn get_return_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = Uuid::parse_str(&id).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, ReturnError::Validation("Invalid return id".into()))
    })?;
    let header: Option<ReturnHeaderRow> = db::query!(
        "SELECT r.return_number, i.invoice_number, i.customer_name, i.customer_rif,
                r.return_type, r.reason, r.total::float8 AS total, r.created_by_name,
                to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
         FROM returns r JOIN invoices i ON i.id = r.invoice_id WHERE r.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(header) = header else {
        return Err(crate::shared::infrastructure::i18n::http_error(404, ReturnError::NotFound(id)));
    };
    let lines: Vec<ReturnLineRow> = db::query!(
        "SELECT p.code AS product_code, p.name AS product_name,
                rl.quantity::float8 AS quantity, rl.unit_price::float8 AS unit_price,
                rl.line_total::float8 AS line_total,
                (SELECT string_agg(COALESCE(w.name, ''), ', ')
                 FROM return_line_allocations a
                 LEFT JOIN warehouses w ON w.id = a.warehouse_id
                 WHERE a.return_line_id = rl.id) AS warehouses
         FROM return_lines rl
         LEFT JOIN products p ON p.id = rl.product_id
         WHERE rl.return_id = {id} ORDER BY rl.id"
    )
    .select_as()
    .await?;
    let data = ReturnDocumentData {
        header: ReturnDocumentHeader {
            return_number: header.return_number,
            invoice_number: header.invoice_number.unwrap_or_default(),
            customer_name: header.customer_name,
            customer_rif: header.customer_rif,
            return_type: header.return_type,
            reason: header.reason,
            total: header.total,
            created_by_name: header.created_by_name,
            created_at: header.created_at,
        },
        lines: lines
            .into_iter()
            .map(|line| ReturnDocumentLine {
                product_code: line.product_code.unwrap_or_default(),
                product_name: line.product_name,
                quantity: line.quantity,
                unit_price: line.unit_price,
                subtotal: line.line_total,
                warehouses: line.warehouses.unwrap_or_default(),
            })
            .collect(),
    };
    let bytes = ReturnPdfGenerator::new().render_return(&data);
    Ok(Download::new(
        file_name("shared.reports.files.returnDocument", Some(&id.to_string()), "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn get_returns_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ReturnsReportQuery>,
) -> laravel::Result<Download> {
    let date_from = query.date_from;
    let date_to = query.date_to;
    let customer_id = query.customer_id;
    let return_type = query.return_type;
    let search = query.search.map(|term| format!("%{}%", term.trim().to_lowercase()));
    let rows: Vec<ReturnListRowDb> = db::query!(
        "SELECT r.return_number, i.invoice_number, i.customer_name, r.return_type,
                r.total::float8 AS total,
                to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
         FROM returns r LEFT JOIN invoices i ON i.id = r.invoice_id
         WHERE r.status <> 'CANCELLED'
           AND ({date_from}::text IS NULL OR r.created_at >= {date_from}::date)
           AND ({date_to}::text IS NULL OR r.created_at < ({date_to}::date + INTERVAL '1 day'))
           AND ({customer_id}::uuid IS NULL OR r.customer_id = {customer_id}::uuid)
           AND ({return_type}::text IS NULL OR r.return_type = {return_type}::text)
           AND ({search}::text IS NULL OR r.return_number ILIKE {search}::text
                OR r.reason ILIKE {search}::text
                OR COALESCE(i.customer_name, '') ILIKE {search}::text)
         ORDER BY r.created_at DESC, r.id DESC"
    )
    .select_as()
    .await?;
    let data: Vec<ReturnListRow> = rows
        .into_iter()
        .map(|row| ReturnListRow {
            return_number: row.return_number,
            invoice_number: row.invoice_number.unwrap_or_default(),
            customer_name: row.customer_name,
            return_type: row.return_type,
            total: row.total,
            created_at: row.created_at,
        })
        .collect();
    let bytes = ReturnPdfGenerator::new().render_returns_report(&data);
    Ok(Download::new(
        file_name("shared.reports.files.returnsReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/returns/{id}/pdf", get_return_pdf);
    route.get("/reports/returns/pdf", get_returns_report_pdf);
}
