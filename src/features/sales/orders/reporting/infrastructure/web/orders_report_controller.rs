use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::orders::domain::exceptions::OrderError;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct OrdersReportPdfQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub mode: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct OrderReportRow {
    order_number: String,
    customer_name: String,
    status: String,
    subtotal: String,
    created_at: String,
    line_count: String,
    has_invoice: bool,
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, OrderError::Validation(format!("Invalid order id: {raw}")))
    })
}

fn status_label(status: &str) -> String {
    let key = match status {
        "DRAFT" => "draft",
        "CONFIRMED" => "confirmed",
        "INVOICED" => "invoiced",
        "IN_PREPARATION" => "inPreparation",
        "READY_FOR_DISPATCH" => "readyForDispatch",
        "DISPATCHED" => "dispatched",
        "DELIVERED" => "delivered",
        "CANCELLED" => "cancelled",
        _ => return status.to_owned(),
    };
    messages::text(&format!("sales.orders.reports.{key}")).to_owned()
}

fn money(value: &str) -> String {
    messages::money(value)
}

async fn load_rows(query: OrdersReportPdfQuery) -> laravel::Result<(Vec<OrderReportRow>, String)> {
    let mode = query.mode.unwrap_or_else(|| "simple".to_owned());
    let detailed = mode.eq_ignore_ascii_case("detailed");
    let date_from = query.date_from;
    let date_to = query.date_to;
    let customer_id = query.customer_id;
    let status = query.status;
    let rows = if detailed {
        db::query!(
            "SELECT o.order_number, o.customer_name, o.status, o.subtotal::text AS subtotal,
                    to_char(o.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at,
                    (SELECT COUNT(*) FROM order_lines l WHERE l.order_id = o.id)::text AS line_count,
                    (o.invoice_id IS NOT NULL) AS has_invoice
             FROM orders o
             WHERE ({date_from}::text IS NULL OR o.created_at >= {date_from}::date)
               AND ({date_to}::text IS NULL OR o.created_at < ({date_to}::date + INTERVAL '1 day'))
               AND ({customer_id}::uuid IS NULL OR o.customer_id = {customer_id}::uuid)
               AND ({status}::text IS NULL OR o.status = {status})
             ORDER BY o.created_at DESC LIMIT 2000"
        )
        .select_as::<OrderReportRow>()
        .await?
    } else {
        db::query!(
            "SELECT o.order_number, o.customer_name, o.status, o.subtotal::text AS subtotal,
                    to_char(o.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at,
                    '0'::text AS line_count,
                    false AS has_invoice
             FROM orders o
             WHERE ({date_from}::text IS NULL OR o.created_at >= {date_from}::date)
               AND ({date_to}::text IS NULL OR o.created_at < ({date_to}::date + INTERVAL '1 day'))
               AND ({customer_id}::uuid IS NULL OR o.customer_id = {customer_id}::uuid)
               AND ({status}::text IS NULL OR o.status = {status})
             ORDER BY o.created_at DESC LIMIT 2000"
        )
        .select_as::<OrderReportRow>()
        .await?
    };
    Ok((rows, mode))
}

fn report_pdf(rows: &[OrderReportRow], mode: &str) -> Vec<u8> {
    let detailed = mode.eq_ignore_ascii_case("detailed");
    let columns = if detailed {
        vec![
            Column::new(messages::text("sales.orders.reports.orderNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.orders.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.orders.reports.lines"), 1.5, Align::Center),
            Column::new(messages::text("sales.orders.reports.invoice"), 1.5, Align::Center),
            Column::new(messages::text("sales.orders.reports.status"), 2.0, Align::Center),
            Column::new(messages::text("sales.orders.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.orders.reports.date"), 1.5, Align::Center),
        ]
    } else {
        vec![
            Column::new(messages::text("sales.orders.reports.orderNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.orders.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.orders.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.orders.reports.date"), 2.0, Align::Center),
        ]
    };
    let data: Vec<Vec<String>> = rows.iter().map(|order| {
        let total = money(&order.subtotal);
        let date = messages::datetime_dd_mm_yyyy(&order.created_at);
        if detailed {
            vec![
                order.order_number.clone(),
                order.customer_name.clone(),
                order.line_count.clone(),
                if order.has_invoice { messages::text("sales.orders.reports.yes").to_owned() } else { "-".to_owned() },
                status_label(&order.status),
                total,
                date,
            ]
        } else {
            vec![order.order_number.clone(), order.customer_name.clone(), total, date]
        }
    }).collect();
    let confirmed = rows.iter().filter(|o| o.status == "CONFIRMED").count() as i64;
    let invoiced = rows.iter().filter(|o| o.status == "INVOICED").count() as i64;
    let cancelled = rows.iter().filter(|o| o.status == "CANCELLED").count() as i64;
    let draft = rows.iter().filter(|o| o.status == "DRAFT").count() as i64;
    let trailing = vec![
        format!("{}{}", messages::text("sales.orders.reports.totalOrders"), rows.len()),
        messages::format_counts(
            messages::text("sales.orders.reports.confirmedDInvoicedDCancelledDDraftD"),
            &[confirmed, invoiced, cancelled, draft],
        ),
    ];
    let mode_label = if detailed {
        messages::text("sales.orders.reports.detailed")
    } else {
        messages::text("sales.orders.reports.simple")
    };
    let subtitle = format!(
        "{}{}{}{}{}{}{}{}",
        messages::text("sales.orders.reports.generatedOn"),
        messages::today_dd_mm_yyyy(),
        messages::text("sales.orders.reports.mode"),
        mode_label,
        messages::text("sales.orders.reports.total"),
        rows.len(),
        messages::text("sales.orders.reports.orders"),
        ""
    );
    pdf::render_table(
        messages::text("sales.orders.reports.ordersReport"),
        Some(&subtitle),
        &columns,
        &data,
        &trailing,
    )
}

pub async fn get_order_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Download> {
    let id = parse_id(id)?;
    #[derive(Debug, db::FromRow)]
    struct HeaderRow {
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
    struct LineRow {
        product_code: Option<String>,
        product_name: String,
        quantity: String,
        unit_price: String,
        line_total: String,
    }
    let header: Option<HeaderRow> = db::query!(
        "SELECT order_number, customer_name, customer_rif, status, subtotal::text AS subtotal, notes,
                invoice_number, cancelled_reason, to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
         FROM orders WHERE id = {id}"
    ).select_one_as().await?;
    let Some(header) = header else {
        return Err(crate::shared::infrastructure::i18n::http_error(404, OrderError::NotFound(id)));
    };
    let lines: Vec<LineRow> = db::query!(
        "SELECT product_code, product_name, quantity::text AS quantity, unit_price::text AS unit_price, line_total::text AS line_total
         FROM order_lines WHERE order_id = {id} ORDER BY product_name"
    ).select_as().await?;
    let subtotal: f64 = header.subtotal.parse().unwrap_or(0.0);
    let mut blocks = vec![
        DocBlock::SectionTitle(messages::text("sales.orders.reports.customerDetails").to_owned()),
        DocBlock::InfoGrid(vec![
            InfoItem::new(messages::text("sales.orders.reports.customerLabel"), header.customer_name.clone()),
            InfoItem::new(messages::text("sales.orders.reports.taxId"), header.customer_rif.clone().unwrap_or_else(|| "-".to_owned())),
        ]),
        DocBlock::SectionTitle(messages::text("sales.orders.reports.invoiceDetails").to_owned()),
        DocBlock::Table {
            columns: vec![
                Column::new(messages::text("sales.orders.reports.code"), 2.0, Align::Center),
                Column::new(messages::text("sales.orders.reports.description"), 4.0, Align::Left),
                Column::new(messages::text("sales.orders.reports.quantity"), 2.0, Align::Center),
                Column::new(messages::text("sales.orders.reports.unitPrice"), 2.0, Align::Right),
                Column::new(messages::text("sales.orders.reports.totalLabel"), 2.0, Align::Right),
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
            InfoItem::new(messages::text("sales.orders.reports.subtotal"), format!("$ {}", messages::decimal_es(subtotal, 2))),
            InfoItem::new(messages::text("sales.orders.reports.totalPaid"), "$ 0,00".to_owned()),
            InfoItem::new(messages::text("sales.orders.reports.outstandingBalance"), format!("$ {}", messages::decimal_es(subtotal, 2))),
        ]),
    ];
    if let Some(notes) = header.notes.as_ref().filter(|value| !value.trim().is_empty()) {
        blocks.push(DocBlock::SectionTitle(messages::text("sales.orders.reports.notes").to_owned()));
        blocks.push(DocBlock::Text(notes.clone()));
    }
    if header.status == "CANCELLED" {
        if let Some(reason) = header.cancelled_reason.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(messages::text("sales.orders.reports.cancellationReason").to_owned()));
            blocks.push(DocBlock::Text(reason.clone()));
        }
    }
    let mut extra = Vec::new();
    if let Some(invoice_number) = header.invoice_number {
        extra.push(format!("{}: {invoice_number}", messages::text("sales.orders.reports.invoice")));
    }
    let spec = DocumentSpec {
        right_title: format!("{}{}", messages::text("sales.orders.reports.orderNo"), header.order_number),
        right_subtitle: format!("{}{}", messages::text("sales.orders.reports.dateLabel"), messages::datetime_dd_mm_yyyy(&header.created_at)),
        right_extra: extra,
        blocks,
    };
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.orderDocument", Some(&id.to_string()), "pdf"), pdf::render_document(&spec)).content_type("application/pdf"))
}

pub async fn get_orders_report_pdf(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<OrdersReportPdfQuery>,
) -> laravel::Result<Download> {
    let (rows, mode) = load_rows(query).await?;
    let bytes = report_pdf(&rows, &mode);
    Ok(Download::new(crate::shared::infrastructure::report::messages::file_name("shared.reports.files.ordersReport", Some(&messages::today_dd_mm_yyyy().replace('/', "-")), "pdf"), bytes)
        .content_type("application/pdf"))
}

pub fn protected_routes(route: &mut Router) {
    route.get("/reports/orders/{id}/pdf", get_order_pdf);
    route.get("/reports/orders/pdf", get_orders_report_pdf);
}
