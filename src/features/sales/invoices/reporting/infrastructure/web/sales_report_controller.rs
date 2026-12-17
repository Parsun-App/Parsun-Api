use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};
use crate::shared::infrastructure::report::xlsx;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct SalesReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_ids: Option<Vec<Uuid>>,
    pub limit: Option<i64>,
    pub group_by: Option<String>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct TopProductsReportQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub category_ids: Option<Vec<Uuid>>,
    pub limit: Option<i64>,
}

#[derive(Debug, db::FromRow)]
struct SalesRow {
    group_label: String,
    invoice_count: String,
    quantity: String,
    total: String,
}

#[derive(Debug, db::FromRow)]
struct TopProductRow {
    code: Option<String>,
    name: String,
    invoice_count: String,
    stock_quantity: String,
    quantity: String,
    returned_quantity: String,
    gross_total: String,
}

fn fmt_num(value: &str) -> String {
    messages::number(value)
}

fn subtitle(date_from: &Option<String>, date_to: &Option<String>, limit: &Option<i64>) -> String {
    let period = if date_from.is_none() {
        messages::text("sales.invoices.reports.allDates").to_owned()
    } else {
        format!(
            "{}{}{}",
            messages::date_dd_mm_yyyy(date_from.as_deref().unwrap_or("")),
            messages::text("sales.invoices.reports.to"),
            messages::date_dd_mm_yyyy(date_to.as_deref().unwrap_or(""))
        )
    };
    let limit_label = match limit {
        Some(value) => value.to_string(),
        None => messages::text("sales.invoices.reports.allProductsLimit").to_owned(),
    };
    format!(
        "{}{}{}{}{}{}",
        messages::text("sales.invoices.reports.generatedOn"),
        messages::datetime_dd_mm_yyyy(&format!("{}", laravel::time::today())),
        messages::text("sales.invoices.reports.period"),
        period,
        messages::text("sales.invoices.reports.limitLabel"),
        limit_label
    )
}

async fn sales_rows(query: &SalesReportQuery) -> laravel::Result<Vec<SalesRow>> {
    let date_from = query.date_from.clone();
    let date_to = query.date_to.clone();
    let limit = query.limit.unwrap_or(50).clamp(1, 1000);
    let by_product = query.group_by.as_deref() == Some("product");
    let no_dates = date_from.is_none() && date_to.is_none();
    if by_product {
        if no_dates {
            db::query!(
                "WITH ranked AS (
                     SELECT il.product_code, il.product_name,
                            COALESCE(SUM(il.quantity), 0) AS quantity_value,
                            COALESCE(SUM(il.line_total), 0) AS gross_total_value
                     FROM invoice_lines il
                     GROUP BY il.product_code, il.product_name
                     ORDER BY SUM(il.line_total) DESC
                     LIMIT {limit}
                 ),
                 pairs AS (
                     SELECT r.product_code, r.product_name, il.invoice_id
                     FROM ranked r
                     JOIN invoice_lines il ON il.product_code IS NOT DISTINCT FROM r.product_code
                          AND il.product_name = r.product_name
                     GROUP BY r.product_code, r.product_name, il.invoice_id
                 ),
                 counts AS (
                     SELECT product_code, product_name, COUNT(*)::text AS invoice_count
                     FROM pairs GROUP BY product_code, product_name
                 )
                 SELECT CASE WHEN COALESCE(r.product_code, '') = '' THEN r.product_name
                             ELSE r.product_code || ' · ' || r.product_name END AS group_label,
                        COALESCE(c.invoice_count, '0') AS invoice_count,
                        r.quantity_value::text AS quantity,
                        r.gross_total_value::text AS total
                 FROM ranked r
                 LEFT JOIN counts c ON c.product_code IS NOT DISTINCT FROM r.product_code
                      AND c.product_name = r.product_name
                 ORDER BY r.gross_total_value DESC"
            ).select_as::<SalesRow>().await
        } else {
            db::query!(
                "WITH ranked AS (
                     SELECT il.product_code, il.product_name,
                            COALESCE(SUM(il.quantity), 0) AS quantity_value,
                            COALESCE(SUM(il.line_total), 0) AS gross_total_value
                     FROM invoice_lines il
                     JOIN invoices i ON i.id = il.invoice_id
                     WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                       AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
                     GROUP BY il.product_code, il.product_name
                     ORDER BY SUM(il.line_total) DESC
                     LIMIT {limit}
                 ),
                 pairs AS (
                     SELECT r.product_code, r.product_name, il.invoice_id
                     FROM ranked r
                     JOIN invoice_lines il ON il.product_code IS NOT DISTINCT FROM r.product_code
                          AND il.product_name = r.product_name
                     JOIN invoices i ON i.id = il.invoice_id
                     WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                       AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
                     GROUP BY r.product_code, r.product_name, il.invoice_id
                 ),
                 counts AS (
                     SELECT product_code, product_name, COUNT(*)::text AS invoice_count
                     FROM pairs GROUP BY product_code, product_name
                 )
                 SELECT CASE WHEN COALESCE(r.product_code, '') = '' THEN r.product_name
                             ELSE r.product_code || ' · ' || r.product_name END AS group_label,
                        COALESCE(c.invoice_count, '0') AS invoice_count,
                        r.quantity_value::text AS quantity,
                        r.gross_total_value::text AS total
                 FROM ranked r
                 LEFT JOIN counts c ON c.product_code IS NOT DISTINCT FROM r.product_code
                      AND c.product_name = r.product_name
                 ORDER BY r.gross_total_value DESC"
            ).select_as::<SalesRow>().await
        }
    } else if no_dates {
        db::query!(
            "WITH sums AS (
                 SELECT i.customer_name,
                        COALESCE(SUM(il.quantity), 0) AS quantity_value,
                        COALESCE(SUM(il.line_total), 0) AS gross_total_value
                 FROM invoices i
                 LEFT JOIN invoice_lines il ON il.invoice_id = i.id
                 GROUP BY i.customer_name
             ),
             counts AS (
                 SELECT customer_name, COUNT(*)::text AS invoice_count
                 FROM invoices GROUP BY customer_name
             )
             SELECT s.customer_name AS group_label, c.invoice_count,
                    s.quantity_value::text AS quantity, s.gross_total_value::text AS total
             FROM sums s
             JOIN counts c ON c.customer_name = s.customer_name
             ORDER BY s.gross_total_value DESC
             LIMIT {limit}"
        ).select_as::<SalesRow>().await
    } else {
        db::query!(
            "WITH filtered AS (
                 SELECT i.id, i.customer_name
                 FROM invoices i
                 WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                   AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
             ),
             sums AS (
                 SELECT f.customer_name,
                        COALESCE(SUM(il.quantity), 0) AS quantity_value,
                        COALESCE(SUM(il.line_total), 0) AS gross_total_value
                 FROM filtered f
                 LEFT JOIN invoice_lines il ON il.invoice_id = f.id
                 GROUP BY f.customer_name
             ),
             counts AS (
                 SELECT customer_name, COUNT(*)::text AS invoice_count
                 FROM filtered GROUP BY customer_name
             )
             SELECT s.customer_name AS group_label, c.invoice_count,
                    s.quantity_value::text AS quantity, s.gross_total_value::text AS total
             FROM sums s
             JOIN counts c ON c.customer_name = s.customer_name
             ORDER BY s.gross_total_value DESC
             LIMIT {limit}"
        ).select_as::<SalesRow>().await
    }
}

async fn top_product_rows(query: &TopProductsReportQuery) -> laravel::Result<Vec<TopProductRow>> {
    let date_from = query.date_from.clone();
    let date_to = query.date_to.clone();
    let limit = query.limit.unwrap_or(50).clamp(1, 1000);
    if date_from.is_none() && date_to.is_none() {
        db::query!(
            "WITH ranked AS (
                 SELECT il.product_id, il.product_code AS code, il.product_name AS name,
                        COALESCE(SUM(il.quantity), 0) AS quantity_value,
                        COALESCE(SUM(il.returned_quantity), 0) AS returned_value,
                        COALESCE(SUM(il.line_total), 0) AS gross_total_value
                 FROM invoice_lines il
                 GROUP BY il.product_id, il.product_code, il.product_name
                 ORDER BY SUM(il.line_total) DESC
                 LIMIT {limit}
             )
             SELECT r.code, r.name,
                    (SELECT COUNT(DISTINCT il.invoice_id)::text FROM invoice_lines il
                     WHERE il.product_id = r.product_id
                       AND il.product_code IS NOT DISTINCT FROM r.code
                       AND il.product_name = r.name) AS invoice_count,
                    COALESCE((SELECT SUM(ws.quantity) FROM warehouse_stock ws WHERE ws.product_id = r.product_id), 0)::text AS stock_quantity,
                    r.quantity_value::text AS quantity,
                    r.returned_value::text AS returned_quantity,
                    r.gross_total_value::text AS gross_total
             FROM ranked r
             ORDER BY r.gross_total_value DESC"
        ).select_as::<TopProductRow>().await
    } else {
        db::query!(
            "WITH ranked AS (
                 SELECT il.product_id, il.product_code AS code, il.product_name AS name,
                        COALESCE(SUM(il.quantity), 0) AS quantity_value,
                        COALESCE(SUM(il.returned_quantity), 0) AS returned_value,
                        COALESCE(SUM(il.line_total), 0) AS gross_total_value
                 FROM invoice_lines il
                 JOIN invoices i ON i.id = il.invoice_id
                 WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                   AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
                 GROUP BY il.product_id, il.product_code, il.product_name
                 ORDER BY SUM(il.line_total) DESC
                 LIMIT {limit}
             )
             SELECT r.code, r.name,
                    (SELECT COUNT(DISTINCT il.invoice_id)::text FROM invoice_lines il
                     JOIN invoices i ON i.id = il.invoice_id
                     WHERE il.product_id = r.product_id
                       AND il.product_code IS NOT DISTINCT FROM r.code
                       AND il.product_name = r.name
                       AND ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
                       AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)) AS invoice_count,
                    COALESCE((SELECT SUM(ws.quantity) FROM warehouse_stock ws WHERE ws.product_id = r.product_id), 0)::text AS stock_quantity,
                    r.quantity_value::text AS quantity,
                    r.returned_value::text AS returned_quantity,
                    r.gross_total_value::text AS gross_total
             FROM ranked r
             ORDER BY r.gross_total_value DESC"
        ).select_as::<TopProductRow>().await
    }
}

fn sales_pdf(rows: &[SalesRow], query: &SalesReportQuery) -> Vec<u8> {
    let columns = vec![
        Column::new(messages::text("sales.invoices.reports.customer"), 4.0, Align::Left),
        Column::new(messages::text("sales.invoices.reports.invoiceCount"), 1.0, Align::Center),
        Column::new(messages::text("sales.invoices.reports.quantitySold"), 1.3, Align::Right),
        Column::new(messages::text("sales.invoices.reports.totalLabel"), 1.6, Align::Right),
    ];
    let mut total_quantity = 0.0f64;
    let mut total_amount = 0.0f64;
    let data: Vec<Vec<String>> = rows.iter().map(|row| {
        total_quantity += row.quantity.parse::<f64>().unwrap_or(0.0);
        total_amount += row.total.parse::<f64>().unwrap_or(0.0);
        vec![row.group_label.clone(), row.invoice_count.clone(), fmt_num(&row.quantity), fmt_num(&row.total)]
    }).collect();
    let trailing = vec![
        format!("{}{}", messages::text("sales.invoices.reports.totalQuantity"), fmt_num(&total_quantity.to_string())),
        format!("{}: ${}", messages::text("sales.invoices.reports.totalLabel"), fmt_num(&total_amount.to_string())),
    ];
    let sub = subtitle(&query.date_from, &query.date_to, &query.limit);
    pdf::render_table(messages::text("sales.invoices.reports.salesReport"), Some(&sub), &columns, &data, &trailing)
}

fn top_products_pdf(rows: &[TopProductRow], query: &TopProductsReportQuery) -> Vec<u8> {
    let columns = vec![
        Column::new(messages::text("sales.invoices.reports.rank"), 0.6, Align::Center),
        Column::new(messages::text("sales.invoices.reports.productLabel"), 4.0, Align::Left),
        Column::new(messages::text("sales.invoices.reports.invoiceCount"), 0.9, Align::Center),
        Column::new(messages::text("sales.invoices.reports.stock"), 1.0, Align::Right),
        Column::new(messages::text("sales.invoices.reports.quantitySold"), 1.2, Align::Right),
        Column::new(messages::text("sales.invoices.reports.returnedQuantity"), 1.0, Align::Right),
        Column::new(messages::text("sales.invoices.reports.totalLabel"), 1.4, Align::Right),
        Column::new(messages::text("sales.invoices.reports.returns"), 1.3, Align::Right),
        Column::new(messages::text("sales.invoices.reports.netTotal"), 1.5, Align::Right),
    ];
    let mut totals = (0.0f64, 0.0f64, 0.0f64);
    let data: Vec<Vec<String>> = rows.iter().enumerate().map(|(index, row)| {
        let quantity = row.quantity.parse::<f64>().unwrap_or(0.0);
        let returned = row.returned_quantity.parse::<f64>().unwrap_or(0.0);
        let gross = row.gross_total.parse::<f64>().unwrap_or(0.0);
        totals.0 += quantity;
        totals.1 += returned;
        totals.2 += gross;
        let label = match &row.code {
            Some(code) if !code.trim().is_empty() => format!("{} · {}", code.trim(), row.name),
            _ => row.name.clone(),
        };
        vec![
            (index + 1).to_string(),
            label,
            row.invoice_count.clone(),
            messages::decimal_es(row.stock_quantity.parse::<f64>().unwrap_or(0.0), 2),
            messages::decimal_es(quantity, 2),
            messages::decimal_es(returned, 2),
            fmt_num(&row.gross_total),
            fmt_num("0"),
            fmt_num(&row.gross_total),
        ]
    }).collect();
    let trailing = vec![
        format!("{}{}", messages::text("sales.invoices.reports.totalProducts"), rows.len()),
        format!("{}{}", messages::text("sales.invoices.reports.totalQuantity"), fmt_num(&totals.0.to_string())),
        format!("{}{}", messages::text("sales.invoices.reports.totalReturnedQuantity"), fmt_num(&totals.1.to_string())),
        format!("{}: ${}", messages::text("sales.invoices.reports.totalLabel"), fmt_num(&totals.2.to_string())),
        format!("{}: $0.00", messages::text("sales.invoices.reports.returns")),
        format!("{}: ${}", messages::text("sales.invoices.reports.netTotal"), fmt_num(&totals.2.to_string())),
    ];
    let sub = subtitle(&query.date_from, &query.date_to, &query.limit);
    pdf::render_table(messages::text("sales.invoices.reports.topProductsReport"), Some(&sub), &columns, &data, &trailing)
}

pub async fn get_sales_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<SalesReportQuery>,
) -> laravel::Result<Download> {
    let rows = sales_rows(&query).await?;
    let bytes = sales_pdf(&rows, &query);
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.salesByCustomerReport", None, "pdf"), bytes).content_type("application/pdf"))
}

pub async fn get_sales_report_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<SalesReportQuery>,
) -> laravel::Result<Download> {
    let rows = sales_rows(&query).await?;
    let headers = [
        messages::text("sales.invoices.reports.customer"),
        messages::text("sales.invoices.reports.invoiceCount"),
        messages::text("sales.invoices.reports.quantitySold"),
        messages::text("sales.invoices.reports.totalLabel"),
    ];
    let data: Vec<Vec<String>> = rows.iter().map(|row| vec![row.group_label.clone(), row.invoice_count.clone(), fmt_num(&row.quantity), fmt_num(&row.total)]).collect();
    let bytes = xlsx::render(&headers, &data);
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.salesByCustomerReport", None, "xlsx"), bytes)
        .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub async fn get_top_products_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<TopProductsReportQuery>,
) -> laravel::Result<Download> {
    let rows = top_product_rows(&query).await?;
    let bytes = top_products_pdf(&rows, &query);
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.topProductsReport", None, "pdf"), bytes).content_type("application/pdf"))
}

pub async fn get_top_products_report_excel(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<TopProductsReportQuery>,
) -> laravel::Result<Download> {
    let rows = top_product_rows(&query).await?;
    let headers = [
        messages::text("sales.invoices.reports.rank"),
        messages::text("sales.invoices.reports.productLabel"),
        messages::text("sales.invoices.reports.invoiceCount"),
        messages::text("sales.invoices.reports.stock"),
        messages::text("sales.invoices.reports.quantitySold"),
        messages::text("sales.invoices.reports.returnedQuantity"),
        messages::text("sales.invoices.reports.totalLabel"),
        messages::text("sales.invoices.reports.returns"),
        messages::text("sales.invoices.reports.netTotal"),
    ];
    let data: Vec<Vec<String>> = rows.iter().enumerate().map(|(index, row)| vec![
        (index + 1).to_string(),
        match &row.code { Some(code) if !code.trim().is_empty() => format!("{} · {}", code.trim(), row.name), _ => row.name.clone() },
        row.invoice_count.clone(),
        messages::decimal_es(row.stock_quantity.parse::<f64>().unwrap_or(0.0), 2),
        messages::decimal_es(row.quantity.parse::<f64>().unwrap_or(0.0), 2),
        messages::decimal_es(row.returned_quantity.parse::<f64>().unwrap_or(0.0), 2),
        fmt_num(&row.gross_total),
        fmt_num("0"),
        fmt_num(&row.gross_total),
    ]).collect();
    let bytes = xlsx::render(&headers, &data);
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.topProductsReport", None, "xlsx"), bytes)
        .content_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/sales/pdf", get_sales_report_pdf);
    route.get("/reports/sales/excel", get_sales_report_excel);
    route.get("/reports/sales/top-products/pdf", get_top_products_report_pdf);
    route.get("/reports/sales/top-products/excel", get_top_products_report_excel);
}
