use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::quotes::domain::exceptions::QuoteError;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct QuotesReportPdfQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub mode: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct QuoteReportRow {
    quote_number: String,
    customer_name: String,
    status: String,
    subtotal: String,
    created_at: String,
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, QuoteError::Validation(format!("Invalid quote id: {raw}")))
    })
}

fn status_label(status: &str) -> String {
    let key = match status {
        "DRAFT" => "draft",
        "CONVERTED_TO_ORDER" => "order",
        "CONVERTED_TO_INVOICE" => "invoice",
        "CANCELLED" => "cancelled",
        _ => return status.to_owned(),
    };
    messages::text(&format!("sales.quotes.reports.{key}")).to_owned()
}

fn money(value: &str) -> String {
    messages::money(value)
}

async fn load_rows(query: QuotesReportPdfQuery) -> laravel::Result<(Vec<QuoteReportRow>, String)> {
    let mode = query.mode.unwrap_or_else(|| "simple".to_owned());
    let date_from = query.date_from;
    let date_to = query.date_to;
    let customer_id = query.customer_id;
    let status = query.status;
    let rows = db::query!(
        "SELECT q.quote_number, q.customer_name, q.status, q.subtotal::text AS subtotal,
                to_char(q.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
         FROM quotes q
         WHERE ({date_from}::text IS NULL OR q.created_at >= {date_from}::date)
           AND ({date_to}::text IS NULL OR q.created_at < ({date_to}::date + INTERVAL '1 day'))
           AND ({customer_id}::uuid IS NULL OR q.customer_id = {customer_id}::uuid)
           AND ({status}::text IS NULL OR q.status = {status})
         ORDER BY q.created_at DESC LIMIT 2000"
    ).select_as::<QuoteReportRow>().await?;
    Ok((rows, mode))
}

fn report_pdf(rows: &[QuoteReportRow], mode: &str) -> Vec<u8> {
    let detailed = mode.eq_ignore_ascii_case("detailed");
    let columns = if detailed {
        vec![
            Column::new(messages::text("sales.quotes.reports.quoteNoLabel"), 3.0, Align::Left),
            Column::new(messages::text("sales.quotes.reports.customerLabel"), 3.0, Align::Left),
            Column::new(messages::text("sales.quotes.reports.status"), 2.0, Align::Center),
            Column::new(messages::text("sales.quotes.reports.total"), 2.0, Align::Right),
            Column::new(messages::text("sales.quotes.reports.dateLabel"), 2.0, Align::Center),
        ]
    } else {
        vec![
            Column::new(messages::text("sales.quotes.reports.quoteNoLabel"), 3.0, Align::Left),
            Column::new(messages::text("sales.quotes.reports.customerLabel"), 3.0, Align::Left),
            Column::new(messages::text("sales.quotes.reports.total"), 2.0, Align::Right),
            Column::new(messages::text("sales.quotes.reports.dateLabel"), 2.0, Align::Center),
        ]
    };
    let data: Vec<Vec<String>> = rows.iter().map(|quote| {
        let total = money(&quote.subtotal);
        let date = messages::datetime_dd_mm_yyyy(&quote.created_at);
        if detailed {
            vec![quote.quote_number.clone(), quote.customer_name.clone(), status_label(&quote.status), total, date]
        } else {
            vec![quote.quote_number.clone(), quote.customer_name.clone(), total, date]
        }
    }).collect();
    let draft = rows.iter().filter(|q| q.status == "DRAFT").count() as i64;
    let to_order = rows.iter().filter(|q| q.status == "CONVERTED_TO_ORDER").count() as i64;
    let to_invoice = rows.iter().filter(|q| q.status == "CONVERTED_TO_INVOICE").count() as i64;
    let cancelled = rows.iter().filter(|q| q.status == "CANCELLED").count() as i64;
    let trailing = vec![
        format!("{}{}", messages::text("sales.quotes.reports.totalQuotes"), rows.len()),
        messages::format_counts(
            messages::text("sales.quotes.reports.draftDConvertedToOrderDConvertedToInvoiceDCancelledD"),
            &[draft, to_order, to_invoice, cancelled],
        ),
    ];
    let mode_label = if detailed { messages::text("sales.quotes.reports.detailed") } else { messages::text("sales.quotes.reports.simple") };
    let subtitle = format!(
        "{}{}{}{}{}{}{}{}",
        messages::text("sales.quotes.reports.generatedOn"),
        messages::today_dd_mm_yyyy(),
        messages::text("sales.quotes.reports.mode"),
        mode_label,
        messages::text("sales.quotes.reports.totalLabel"),
        rows.len(),
        messages::text("sales.quotes.reports.quotes"),
        ""
    );
    pdf::render_table(
        messages::text("sales.quotes.reports.quotesReport"),
        Some(&subtitle),
        &columns,
        &data,
        &trailing,
    )
}

pub async fn get_quote_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_id(id)?;
    #[derive(Debug, db::FromRow)]
    struct HeaderRow {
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
    struct LineRow {
        product_code: Option<String>,
        product_name: String,
        quantity: String,
        unit_price: String,
        line_total: String,
    }
    let header: Option<HeaderRow> = db::query!(
        "SELECT quote_number, customer_name, customer_rif, status, subtotal::text AS subtotal, notes,
                cancelled_reason, to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
         FROM quotes WHERE id = {id}"
    ).select_one_as().await?;
    let Some(header) = header else {
        return Err(crate::shared::infrastructure::i18n::http_error(404, QuoteError::NotFound(id)));
    };
    let lines: Vec<LineRow> = db::query!(
        "SELECT product_code, product_name, quantity::text AS quantity, unit_price::text AS unit_price, line_total::text AS line_total
         FROM quote_lines WHERE quote_id = {id} ORDER BY product_name"
    ).select_as().await?;
    let subtotal: f64 = header.subtotal.parse().unwrap_or(0.0);
    let mut blocks = vec![
        DocBlock::SectionTitle(messages::text("sales.quotes.reports.customerDetails").to_owned()),
        DocBlock::InfoGrid(vec![
            InfoItem::new(messages::text("sales.quotes.reports.customer"), header.customer_name.clone()),
            InfoItem::new(messages::text("sales.quotes.reports.taxId"), header.customer_rif.clone().unwrap_or_else(|| "-".to_owned())),
        ]),
        DocBlock::SectionTitle(messages::text("sales.quotes.reports.quoteDetails").to_owned()),
        DocBlock::Table {
            columns: vec![
                Column::new(messages::text("sales.quotes.reports.code"), 2.0, Align::Center),
                Column::new(messages::text("sales.quotes.reports.description"), 4.0, Align::Left),
                Column::new(messages::text("sales.quotes.reports.quantity"), 2.0, Align::Center),
                Column::new(messages::text("sales.quotes.reports.unitPrice"), 2.0, Align::Right),
                Column::new(messages::text("sales.quotes.reports.total"), 2.0, Align::Right),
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
            InfoItem::new(messages::text("sales.quotes.reports.subtotal"), format!("$ {}", messages::decimal_es(subtotal, 2))),
        ]),
    ];
    if let Some(notes) = header.notes.as_ref().filter(|value| !value.trim().is_empty()) {
        blocks.push(DocBlock::SectionTitle(messages::text("sales.quotes.reports.notes").to_owned()));
        blocks.push(DocBlock::Text(notes.clone()));
    }
    if header.status == "CANCELLED" {
        if let Some(reason) = header.cancelled_reason.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(messages::text("sales.quotes.reports.cancellationReason").to_owned()));
            blocks.push(DocBlock::Text(reason.clone()));
        }
    }
    let spec = DocumentSpec {
        right_title: format!("{}{}", messages::text("sales.quotes.reports.quoteNo"), header.quote_number),
        right_subtitle: format!("{}{}", messages::text("sales.quotes.reports.date"), messages::datetime_dd_mm_yyyy(&header.created_at)),
        right_extra: vec![],
        blocks,
    };
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.quoteDocument", Some(&id.to_string()), "pdf"), pdf::render_document(&spec)).content_type("application/pdf"))
}

pub async fn get_quotes_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<QuotesReportPdfQuery>,
) -> laravel::Result<Download> {
    let (rows, mode) = load_rows(query).await?;
    let bytes = report_pdf(&rows, &mode);
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.quotesReport", Some(&messages::today_dd_mm_yyyy().replace('/', "-")), "pdf"), bytes)
        .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/quotes/{id}/pdf", get_quote_pdf);
    route.get("/reports/quotes/pdf", get_quotes_report_pdf);
}
