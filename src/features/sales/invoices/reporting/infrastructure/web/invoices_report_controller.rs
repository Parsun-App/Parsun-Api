use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::domain::exceptions::InvoiceError;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct InvoicesReportPdfQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<Vec<String>>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub mode: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct InvoiceHeaderRow {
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
struct InvoiceLineRow {
    product_code: Option<String>,
    product_name: String,
    quantity: String,
    unit_price: String,
    line_total: String,
}

#[derive(Debug, db::FromRow)]
struct InvoiceListRow {
    invoice_number: String,
    customer_name: String,
    payment_type: Option<String>,
    line_count: String,
    status: String,
    total: String,
    created_at: String,
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, InvoiceError::Validation(format!("Invalid invoice id: {raw}")))
    })
}

fn money(value: &str) -> String {
    messages::money(value)
}

fn payment_label(value: Option<&str>) -> String {
    match value.unwrap_or("-").to_uppercase().as_str() {
        "CASH" => messages::text("sales.invoices.reports.cash").to_owned(),
        "CREDIT" => messages::text("sales.invoices.reports.credit").to_owned(),
        other => other.to_owned(),
    }
}

fn status_label(status: &str) -> String {
    let key = match status {
        "PAID" => "paid",
        "PENDING_PAYMENT" => "pendingPayment",
        "PARTIALLY_PAID" => "partiallyPaid",
        "CANCELLED" => "cancelled",
        "OVERDUE" => "overdue",
        _ => return status.to_owned(),
    };
    messages::text(&format!("sales.invoices.reports.{key}")).to_owned()
}

pub async fn get_invoice_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_id(id)?;
    let header: Option<InvoiceHeaderRow> = db::query!(
        "SELECT invoice_number, order_number, customer_name, customer_rif, status, payment_type,
                subtotal::text AS subtotal, returned_total::text AS returned_total, notes,
                cancelled_reason, to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
         FROM invoices WHERE id = {id}"
    ).select_one_as().await?;
    let Some(header) = header else {
        return Err(crate::shared::infrastructure::i18n::http_error(404, InvoiceError::NotFound(id)));
    };
    let lines: Vec<InvoiceLineRow> = db::query!(
        "SELECT product_code, product_name, quantity::text AS quantity,
                unit_price::text AS unit_price, line_total::text AS line_total
         FROM invoice_lines WHERE invoice_id = {id} ORDER BY id"
    ).select_as().await?;
    let subtotal: f64 = lines.iter().map(|line| line.line_total.parse::<f64>().unwrap_or(0.0)).sum();
    let returned: f64 = header.returned_total.parse().unwrap_or(0.0);
    let total = subtotal - returned;
    let mut blocks = vec![
        DocBlock::SectionTitle(messages::text("sales.invoices.reports.customerDetails").to_owned()),
        DocBlock::InfoGrid(vec![
            InfoItem::new(messages::text("sales.invoices.reports.customerLabel"), header.customer_name.clone()),
            InfoItem::new(messages::text("sales.invoices.reports.taxId"), header.customer_rif.clone().unwrap_or_else(|| "-".to_owned())),
        ]),
        DocBlock::SectionTitle(messages::text("sales.invoices.reports.noteDetails").to_owned()),
        DocBlock::Table {
            columns: vec![
                Column::new(messages::text("sales.invoices.reports.code"), 2.0, Align::Center),
                Column::new(messages::text("sales.invoices.reports.description"), 4.0, Align::Left),
                Column::new(messages::text("sales.invoices.reports.quantity"), 2.0, Align::Center),
                Column::new(messages::text("sales.invoices.reports.unitPrice"), 2.0, Align::Right),
                Column::new(messages::text("sales.invoices.reports.totalLabel"), 2.0, Align::Right),
            ],
            rows: lines.iter().map(|line| vec![
                line.product_code.clone().unwrap_or_else(|| "-".to_owned()),
                line.product_name.clone(),
                format!("{}", messages::decimal_es(line.quantity.parse::<f64>().unwrap_or(0.0), 2)),
                format!("$ {}", messages::decimal_es(line.unit_price.parse::<f64>().unwrap_or(0.0), 2)),
                format!("$ {}", messages::decimal_es(line.line_total.parse::<f64>().unwrap_or(0.0), 2)),
            ]).collect(),
        },
        DocBlock::Totals(vec![
            InfoItem::new(messages::text("sales.invoices.reports.subtotal"), format!("$ {}", messages::decimal_es(subtotal, 2))),
            InfoItem::new(messages::text("sales.invoices.reports.paymentMethod"), payment_label(header.payment_type.as_deref())),
            InfoItem::new(messages::text("sales.invoices.reports.totalLabelAlt"), format!("$ {}", messages::decimal_es(total, 2))),
        ]),
    ];
    if let Some(notes) = header.notes.as_ref().filter(|value| !value.trim().is_empty()) {
        blocks.push(DocBlock::SectionTitle(messages::text("sales.invoices.reports.notes").to_owned()));
        blocks.push(DocBlock::Text(notes.clone()));
    }
    if header.status == "CANCELLED" {
        if let Some(reason) = header.cancelled_reason.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(messages::text("sales.invoices.reports.cancellationReason").to_owned()));
            blocks.push(DocBlock::Text(reason.clone()));
        }
    }
    let mut extra = Vec::new();
    if let Some(order_number) = header.order_number {
        extra.push(format!("{}{}", messages::text("sales.invoices.reports.orderNo"), order_number));
    }
    let spec = DocumentSpec {
        right_title: format!("{}{}", messages::text("sales.invoices.reports.noteNo"), header.invoice_number),
        right_subtitle: format!("{}{}", messages::text("sales.invoices.reports.dateLabel"), messages::datetime_dd_mm_yyyy(&header.created_at)),
        right_extra: extra,
        blocks,
    };
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.invoiceDocument", Some(&id.to_string()), "pdf"), pdf::render_document(&spec)).content_type("application/pdf"))
}

pub async fn get_invoices_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<InvoicesReportPdfQuery>,
) -> laravel::Result<Download> {
    let mode = query.mode.unwrap_or_else(|| "simple".to_owned());
    let detailed = mode.eq_ignore_ascii_case("detailed");
    let date_from = query.date_from;
    let date_to = query.date_to;
    let customer_id = query.customer_id;
    let data: Vec<InvoiceListRow> = if detailed {
        db::query!(
            "SELECT i.invoice_number, i.customer_name, i.payment_type,
                    (SELECT COUNT(*) FROM invoice_lines l WHERE l.invoice_id = i.id)::text AS line_count,
                    i.status,
                    (i.subtotal - COALESCE(i.returned_total, 0))::text AS total,
                    to_char(i.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM invoices i
             WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
               AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
               AND ({customer_id}::uuid IS NULL OR i.customer_id = {customer_id}::uuid)
             ORDER BY i.created_at DESC LIMIT 2000"
        ).select_as().await?
    } else {
        db::query!(
            "SELECT i.invoice_number, i.customer_name, i.payment_type,
                    '0'::text AS line_count,
                    i.status,
                    (i.subtotal - COALESCE(i.returned_total, 0))::text AS total,
                    to_char(i.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM invoices i
             WHERE ({date_from}::text IS NULL OR i.issue_date >= {date_from}::date)
               AND ({date_to}::text IS NULL OR i.issue_date <= {date_to}::date)
               AND ({customer_id}::uuid IS NULL OR i.customer_id = {customer_id}::uuid)
             ORDER BY i.created_at DESC LIMIT 2000"
        ).select_as().await?
    };
    let columns = if detailed {
        vec![
            Column::new(messages::text("sales.invoices.reports.invoiceNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.invoices.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.invoices.reports.paymentType"), 1.5, Align::Center),
            Column::new(messages::text("sales.invoices.reports.lines"), 1.5, Align::Center),
            Column::new(messages::text("sales.invoices.reports.status"), 1.5, Align::Center),
            Column::new(messages::text("sales.invoices.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.invoices.reports.date"), 1.5, Align::Center),
        ]
    } else {
        vec![
            Column::new(messages::text("sales.invoices.reports.invoiceNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.invoices.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.invoices.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.invoices.reports.date"), 2.0, Align::Center),
        ]
    };
    let rows: Vec<Vec<String>> = data.iter().map(|row| {
        let total = money(&row.total);
        let date = messages::datetime_dd_mm_yyyy(&row.created_at);
        if detailed {
            vec![
                row.invoice_number.clone(), row.customer_name.clone(),
                payment_label(row.payment_type.as_deref()), row.line_count.clone(),
                status_label(&row.status), total, date,
            ]
        } else {
            vec![row.invoice_number.clone(), row.customer_name.clone(), total, date]
        }
    }).collect();
    let paid = data.iter().filter(|r| r.status == "PAID").count() as i64;
    let pending = data.iter().filter(|r| r.status == "PENDING_PAYMENT" || r.status == "PARTIALLY_PAID").count() as i64;
    let cancelled = data.iter().filter(|r| r.status == "CANCELLED").count() as i64;
    let draft = data.iter().filter(|r| r.status == "DRAFT").count() as i64;
    let trailing = vec![messages::format_counts(
        messages::text("sales.invoices.reports.paidDPendingDCancelledDDraftD"),
        &[paid, pending, cancelled, draft],
    )];
    let mode_label = if detailed { messages::text("sales.invoices.reports.detailed") } else { messages::text("sales.invoices.reports.simple") };
    let subtitle = format!(
        "{}{}{}{}{}{}{}{}",
        messages::text("sales.invoices.reports.generatedOn"),
        messages::today_dd_mm_yyyy(),
        messages::text("sales.invoices.reports.mode"),
        mode_label,
        messages::text("sales.invoices.reports.total"),
        data.len(),
        messages::text("sales.invoices.reports.invoices"),
        ""
    );
    let bytes = pdf::render_table(
        messages::text("sales.invoices.reports.invoicesReport"),
        Some(&subtitle),
        &columns,
        &rows,
        &trailing,
    );
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.invoicesReport", Some(&messages::today_dd_mm_yyyy().replace('/', "-")), "pdf"), bytes)
        .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/invoices/{id}/pdf", get_invoice_pdf);
    route.get("/reports/invoices/pdf", get_invoices_report_pdf);
}
