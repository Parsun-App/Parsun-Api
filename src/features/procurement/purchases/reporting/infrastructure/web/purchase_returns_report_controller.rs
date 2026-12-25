use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_return_report_model::{
    PurchaseReturnDocumentData, PurchaseReturnDocumentHeader, PurchaseReturnDocumentLine, PurchaseReturnListRow,
};
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_return_report_query::PurchaseReturnsReportQuery;
use crate::features::procurement::purchases::reporting::infrastructure::pdf::purchase_return_pdf_generator::PurchaseReturnPdfGenerator;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

#[derive(Debug, db::FromRow)]
struct PurchaseReturnHeaderRow {
    return_number: String,
    purchase_number: Option<String>,
    supplier_name: Option<String>,
    supplier_rif: Option<String>,
    return_type: String,
    reason: String,
    total: f64,
    created_by_name: String,
    created_at: String,
}

#[derive(Debug, db::FromRow)]
struct PurchaseReturnLineRow {
    product_code: Option<String>,
    product_name: String,
    quantity: f64,
    unit_cost: f64,
    line_total: f64,
    warehouses: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct PurchaseReturnListRowDb {
    return_number: String,
    purchase_number: Option<String>,
    supplier_name: Option<String>,
    return_type: String,
    total: f64,
    created_at: String,
}

pub async fn get_purchase_return_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = Uuid::parse_str(&id).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, PurchaseReturnError::Validation("Invalid return id".into()))
    })?;
    let header: Option<PurchaseReturnHeaderRow> = db::query!(
        "SELECT pr.return_number, p.purchase_number, COALESCE(p.supplier_name, '') AS supplier_name,
                COALESCE(p.supplier_rif, '') AS supplier_rif, pr.return_type, pr.reason,
                pr.total::float8 AS total, pr.created_by_name,
                to_char(pr.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
         FROM purchase_returns pr JOIN purchases p ON p.id = pr.purchase_id WHERE pr.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(header) = header else {
        return Err(crate::shared::infrastructure::i18n::http_error(404, PurchaseReturnError::NotFound(id)));
    };
    let lines: Vec<PurchaseReturnLineRow> = db::query!(
        "SELECT p.code AS product_code, p.name AS product_name,
                l.quantity::float8 AS quantity, l.unit_cost::float8 AS unit_cost,
                l.line_total::float8 AS line_total,
                (SELECT string_agg(COALESCE(w.name, ''), ', ')
                 FROM purchase_return_line_allocations a
                 LEFT JOIN warehouses w ON w.id = a.warehouse_id
                 WHERE a.purchase_return_line_id = l.id) AS warehouses
         FROM purchase_return_lines l
         LEFT JOIN products p ON p.id = l.product_id
         WHERE l.return_id = {id} ORDER BY l.id"
    )
    .select_as()
    .await?;
    let data = PurchaseReturnDocumentData {
        header: PurchaseReturnDocumentHeader {
            return_number: header.return_number,
            purchase_number: header.purchase_number.unwrap_or_default(),
            supplier_name: header.supplier_name.unwrap_or_default(),
            supplier_rif: header.supplier_rif.unwrap_or_default(),
            return_type: header.return_type,
            reason: header.reason,
            total: header.total,
            created_by_name: header.created_by_name,
            created_at: header.created_at,
        },
        lines: lines
            .into_iter()
            .map(|line| PurchaseReturnDocumentLine {
                product_code: line.product_code.unwrap_or_default(),
                product_name: line.product_name,
                quantity: line.quantity,
                unit_cost: line.unit_cost,
                subtotal: line.line_total,
                warehouses: line.warehouses.unwrap_or_default(),
            })
            .collect(),
    };
    let bytes = PurchaseReturnPdfGenerator::new().render_return(&data);
    Ok(Download::new(
        file_name("shared.reports.files.purchaseReturnDocument", Some(&id.to_string()), "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub async fn get_purchase_returns_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<PurchaseReturnsReportQuery>,
) -> laravel::Result<Download> {
    let date_from = query.date_from;
    let date_to = query.date_to;
    let supplier_id = query.supplier_id;
    let purchase_id = query.purchase_id;
    let return_type = query.return_type;
    let search = query.search.map(|term| format!("%{}%", term.trim().to_lowercase()));
    let rows: Vec<PurchaseReturnListRowDb> = db::query!(
        "SELECT pr.return_number, p.purchase_number, COALESCE(p.supplier_name, '') AS supplier_name,
                pr.return_type, pr.total::float8 AS total,
                to_char(pr.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
         FROM purchase_returns pr JOIN purchases p ON p.id = pr.purchase_id
         WHERE pr.status <> 'CANCELLED'
           AND ({date_from}::text IS NULL OR pr.created_at >= {date_from}::date)
           AND ({date_to}::text IS NULL OR pr.created_at < ({date_to}::date + INTERVAL '1 day'))
           AND ({supplier_id}::uuid IS NULL OR pr.supplier_id = {supplier_id}::uuid)
           AND ({purchase_id}::uuid IS NULL OR pr.purchase_id = {purchase_id}::uuid)
           AND ({return_type}::text IS NULL OR pr.return_type = {return_type}::text)
           AND ({search}::text IS NULL OR pr.return_number ILIKE {search}::text
                OR pr.reason ILIKE {search}::text
                OR COALESCE(p.purchase_number, '') ILIKE {search}::text
                OR COALESCE(p.supplier_name, '') ILIKE {search}::text)
         ORDER BY pr.created_at DESC, pr.id DESC"
    )
    .select_as()
    .await?;
    let data: Vec<PurchaseReturnListRow> = rows
        .into_iter()
        .map(|row| PurchaseReturnListRow {
            return_number: row.return_number,
            purchase_number: row.purchase_number.unwrap_or_default(),
            supplier_name: row.supplier_name.unwrap_or_default(),
            return_type: row.return_type,
            total: row.total,
            created_at: row.created_at,
        })
        .collect();
    let bytes = PurchaseReturnPdfGenerator::new().render_returns_report(&data);
    Ok(Download::new(
        file_name("shared.reports.files.purchaseReturnsReport", None, "pdf"),
        bytes,
    )
    .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/purchase-returns/{id}/pdf", get_purchase_return_pdf);
    route.get("/reports/purchase-returns/pdf", get_purchase_returns_report_pdf);
}
