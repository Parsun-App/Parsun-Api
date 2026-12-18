use crate::features::sales::orders::reporting::application::dto::model::{
    order_report_data::OrderDocumentData, order_report_row::OrderReportRow,
};
use crate::features::sales::orders::reporting::application::ports::out::order_pdf_port::OrderPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

pub struct OrderPdfGenerator;
impl OrderPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn money(value: &str) -> String {
    messages::money(value)
}

impl OrderPdfPort for OrderPdfGenerator {
    fn render_order(&self, data: &OrderDocumentData) -> Vec<u8> {
        let header = &data.header;
        let lines = &data.lines;
        let subtotal: f64 = header.subtotal.parse().unwrap_or(0.0);
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("sales.orders.reports.customerDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(
                    messages::text("sales.orders.reports.customerLabel"),
                    header.customer_name.clone(),
                ),
                InfoItem::new(
                    messages::text("sales.orders.reports.taxId"),
                    header.customer_rif.clone().unwrap_or_else(|| "-".to_owned()),
                ),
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
                rows: lines
                    .iter()
                    .map(|line| {
                        vec![
                            line.product_code.clone().unwrap_or_else(|| "-".to_owned()),
                            line.product_name.clone(),
                            format!(
                                "{}",
                                messages::decimal_es(line.quantity.parse::<f64>().unwrap_or(0.0), 2)
                            ),
                            format!(
                                "$ {}",
                                messages::decimal_es(line.unit_price.parse::<f64>().unwrap_or(0.0), 2)
                            ),
                            format!(
                                "$ {}",
                                messages::decimal_es(line.line_total.parse::<f64>().unwrap_or(0.0), 2)
                            ),
                        ]
                    })
                    .collect(),
            },
            DocBlock::Totals(vec![
                InfoItem::new(
                    messages::text("sales.orders.reports.subtotal"),
                    format!("$ {}", messages::decimal_es(subtotal, 2)),
                ),
                InfoItem::new(messages::text("sales.orders.reports.totalPaid"), "$ 0,00".to_owned()),
                InfoItem::new(
                    messages::text("sales.orders.reports.outstandingBalance"),
                    format!("$ {}", messages::decimal_es(subtotal, 2)),
                ),
            ]),
        ];
        if let Some(notes) = header.notes.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(
                messages::text("sales.orders.reports.notes").to_owned(),
            ));
            blocks.push(DocBlock::Text(notes.clone()));
        }
        if header.status == "CANCELLED" {
            if let Some(reason) = header
                .cancelled_reason
                .as_ref()
                .filter(|value| !value.trim().is_empty())
            {
                blocks.push(DocBlock::SectionTitle(
                    messages::text("sales.orders.reports.cancellationReason").to_owned(),
                ));
                blocks.push(DocBlock::Text(reason.clone()));
            }
        }
        let mut extra = Vec::new();
        if let Some(invoice_number) = header.invoice_number.clone() {
            extra.push(format!(
                "{}: {invoice_number}",
                messages::text("sales.orders.reports.invoice")
            ));
        }
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("sales.orders.reports.orderNo"),
                header.order_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("sales.orders.reports.dateLabel"),
                messages::datetime_dd_mm_yyyy(&header.created_at)
            ),
            right_extra: extra,
            blocks,
        };
        pdf::render_document(&spec)
    }

    fn render_report(&self, rows: &[OrderReportRow]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("sales.orders.reports.orderNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.orders.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.orders.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.orders.reports.date"), 2.0, Align::Center),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|order| {
                vec![
                    order.order_number.clone(),
                    order.customer_name.clone(),
                    money(&order.subtotal),
                    messages::datetime_dd_mm_yyyy(&order.created_at),
                ]
            })
            .collect();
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
        let subtitle = format!(
            "{}{}{}{}{}{}",
            messages::text("sales.orders.reports.generatedOn"),
            messages::today_dd_mm_yyyy(),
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
}
