use crate::features::sales::quotes::reporting::application::dto::model::{
    quote_report_data::QuoteDocumentData, quote_report_row::QuoteReportRow,
};
use crate::features::sales::quotes::reporting::application::ports::out::quote_pdf_port::QuotePdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

pub struct QuotePdfGenerator;
impl QuotePdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn money(value: &str) -> String {
    messages::money(value)
}

impl QuotePdfPort for QuotePdfGenerator {
    fn render_quote(&self, data: &QuoteDocumentData) -> Vec<u8> {
        let header = &data.header;
        let lines = &data.lines;
        let subtotal: f64 = header.subtotal.parse().unwrap_or(0.0);
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("sales.quotes.reports.customerDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(
                    messages::text("sales.quotes.reports.customer"),
                    header.customer_name.clone(),
                ),
                InfoItem::new(
                    messages::text("sales.quotes.reports.taxId"),
                    header.customer_rif.clone().unwrap_or_else(|| "-".to_owned()),
                ),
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
            DocBlock::Totals(vec![InfoItem::new(
                messages::text("sales.quotes.reports.subtotal"),
                format!("$ {}", messages::decimal_es(subtotal, 2)),
            )]),
        ];
        if let Some(notes) = header.notes.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(
                messages::text("sales.quotes.reports.notes").to_owned(),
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
                    messages::text("sales.quotes.reports.cancellationReason").to_owned(),
                ));
                blocks.push(DocBlock::Text(reason.clone()));
            }
        }
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("sales.quotes.reports.quoteNo"),
                header.quote_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("sales.quotes.reports.date"),
                messages::datetime_dd_mm_yyyy(&header.created_at)
            ),
            right_extra: vec![],
            blocks,
        };
        pdf::render_document(&spec)
    }

    fn render_report(&self, rows: &[QuoteReportRow]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("sales.quotes.reports.quoteNoLabel"), 3.0, Align::Left),
            Column::new(messages::text("sales.quotes.reports.customerLabel"), 3.0, Align::Left),
            Column::new(messages::text("sales.quotes.reports.total"), 2.0, Align::Right),
            Column::new(messages::text("sales.quotes.reports.dateLabel"), 2.0, Align::Center),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|quote| {
                vec![
                    quote.quote_number.clone(),
                    quote.customer_name.clone(),
                    money(&quote.subtotal),
                    messages::datetime_dd_mm_yyyy(&quote.created_at),
                ]
            })
            .collect();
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
        let subtitle = format!(
            "{}{}{}{}{}{}",
            messages::text("sales.quotes.reports.generatedOn"),
            messages::today_dd_mm_yyyy(),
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
}
