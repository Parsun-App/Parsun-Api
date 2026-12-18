use crate::features::sales::invoices::reporting::application::dto::model::invoice_report_model::{
    InvoiceDocumentData, InvoiceListRow,
};
use crate::features::sales::invoices::reporting::application::ports::out::invoice_pdf_port::InvoicePdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

pub struct InvoicePdfGenerator;

impl InvoicePdfGenerator {
    pub fn new() -> Self {
        Self
    }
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

impl InvoicePdfPort for InvoicePdfGenerator {
    fn render_invoice(&self, data: &InvoiceDocumentData) -> Vec<u8> {
        let header = &data.header;
        let lines = &data.lines;
        let subtotal: f64 = lines
            .iter()
            .map(|line| line.line_total.parse::<f64>().unwrap_or(0.0))
            .sum();
        let returned: f64 = header.returned_total.parse().unwrap_or(0.0);
        let total = subtotal - returned;
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("sales.invoices.reports.customerDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(
                    messages::text("sales.invoices.reports.customerLabel"),
                    header.customer_name.clone(),
                ),
                InfoItem::new(
                    messages::text("sales.invoices.reports.taxId"),
                    header.customer_rif.clone().unwrap_or_else(|| "-".to_owned()),
                ),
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
                    messages::text("sales.invoices.reports.subtotal"),
                    format!("$ {}", messages::decimal_es(subtotal, 2)),
                ),
                InfoItem::new(
                    messages::text("sales.invoices.reports.paymentMethod"),
                    payment_label(header.payment_type.as_deref()),
                ),
                InfoItem::new(
                    messages::text("sales.invoices.reports.totalLabelAlt"),
                    format!("$ {}", messages::decimal_es(total, 2)),
                ),
            ]),
        ];
        if let Some(notes) = header.notes.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(
                messages::text("sales.invoices.reports.notes").to_owned(),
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
                    messages::text("sales.invoices.reports.cancellationReason").to_owned(),
                ));
                blocks.push(DocBlock::Text(reason.clone()));
            }
        }
        let mut extra = Vec::new();
        if let Some(order_number) = header.order_number.clone() {
            extra.push(format!(
                "{}{}",
                messages::text("sales.invoices.reports.orderNo"),
                order_number
            ));
        }
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("sales.invoices.reports.noteNo"),
                header.invoice_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("sales.invoices.reports.dateLabel"),
                messages::datetime_dd_mm_yyyy(&header.created_at)
            ),
            right_extra: extra,
            blocks,
        };
        pdf::render_document(&spec)
    }

    fn render_invoices_report(&self, rows: &[InvoiceListRow]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("sales.invoices.reports.invoiceNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.invoices.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.invoices.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.invoices.reports.date"), 2.0, Align::Center),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                vec![
                    row.invoice_number.clone(),
                    row.customer_name.clone(),
                    money(&row.total),
                    messages::datetime_dd_mm_yyyy(&row.created_at),
                ]
            })
            .collect();
        let paid = rows.iter().filter(|r| r.status == "PAID").count() as i64;
        let pending = rows
            .iter()
            .filter(|r| r.status == "PENDING_PAYMENT" || r.status == "PARTIALLY_PAID")
            .count() as i64;
        let cancelled = rows.iter().filter(|r| r.status == "CANCELLED").count() as i64;
        let draft = rows.iter().filter(|r| r.status == "DRAFT").count() as i64;
        let trailing = vec![messages::format_counts(
            messages::text("sales.invoices.reports.paidDPendingDCancelledDDraftD"),
            &[paid, pending, cancelled, draft],
        )];
        let subtitle = format!(
            "{}{}{}{}{}{}",
            messages::text("sales.invoices.reports.generatedOn"),
            messages::today_dd_mm_yyyy(),
            messages::text("sales.invoices.reports.total"),
            rows.len(),
            messages::text("sales.invoices.reports.invoices"),
            ""
        );
        pdf::render_table(
            messages::text("sales.invoices.reports.invoicesReport"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        )
    }
}
