use crate::features::sales::invoices::reporting::application::dto::model::return_report_model::{
    ReturnDocumentData, ReturnListRow,
};
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

pub struct ReturnPdfGenerator;

impl ReturnPdfGenerator {
    pub fn new() -> Self {
        Self
    }

    pub fn render_return(&self, data: &ReturnDocumentData) -> Vec<u8> {
        let header = &data.header;
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("sales.returns.reports.customerDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(messages::text("sales.returns.reports.customerLabel"), header.customer_name.clone()),
                InfoItem::new(
                    messages::text("sales.returns.reports.taxId"),
                    if header.customer_rif.trim().is_empty() { "-".to_owned() } else { header.customer_rif.clone() },
                ),
            ]),
            DocBlock::SectionTitle(messages::text("sales.returns.reports.returnDetails").to_owned()),
            DocBlock::Table {
                columns: vec![
                    Column::new(messages::text("sales.returns.reports.code"), 2.0, Align::Center),
                    Column::new(messages::text("sales.returns.reports.description"), 4.0, Align::Left),
                    Column::new(messages::text("sales.returns.reports.quantity"), 1.5, Align::Center),
                    Column::new(messages::text("sales.returns.reports.unitPrice"), 2.0, Align::Right),
                    Column::new(messages::text("sales.returns.reports.totalLabel"), 2.0, Align::Right),
                ],
                rows: data
                    .lines
                    .iter()
                    .map(|line| {
                        vec![
                            line.product_code.clone(),
                            line.product_name.clone(),
                            messages::decimal_es(line.quantity, 2),
                            messages::money(&line.unit_price.to_string()),
                            messages::money(&line.subtotal.to_string()),
                        ]
                    })
                    .collect(),
            },
            DocBlock::Totals(vec![
                InfoItem::new(
                    messages::text("sales.returns.reports.returnType"),
                    if header.return_type == "AUTOMATIC" {
                        messages::text("sales.returns.reports.automatic").to_owned()
                    } else {
                        messages::text("sales.returns.reports.manual").to_owned()
                    },
                ),
                InfoItem::new(
                    messages::text("sales.returns.reports.totalLabelAlt"),
                    messages::money(&header.total.to_string()),
                ),
            ]),
        ];
        if !header.reason.trim().is_empty() {
            blocks.push(DocBlock::SectionTitle(messages::text("sales.returns.reports.reason").to_owned()));
            blocks.push(DocBlock::Text(header.reason.clone()));
        }
        let extra = vec![format!(
            "{}{}",
            messages::text("sales.returns.reports.invoiceNo"),
            header.invoice_number
        )];
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("sales.returns.reports.returnNo"),
                header.return_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("sales.returns.reports.dateLabel"),
                messages::datetime_dd_mm_yyyy(&header.created_at)
            ),
            right_extra: extra,
            blocks,
        };
        pdf::render_document(&spec)
    }

    pub fn render_returns_report(&self, rows: &[ReturnListRow]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("sales.returns.reports.returnNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.returns.reports.invoiceNo"), 2.0, Align::Left),
            Column::new(messages::text("sales.returns.reports.customer"), 3.0, Align::Left),
            Column::new(messages::text("sales.returns.reports.returnType"), 2.0, Align::Center),
            Column::new(messages::text("sales.returns.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("sales.returns.reports.date"), 2.0, Align::Center),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                vec![
                    row.return_number.clone(),
                    row.invoice_number.clone(),
                    row.customer_name.clone(),
                    if row.return_type == "AUTOMATIC" {
                        messages::text("sales.returns.reports.automatic").to_owned()
                    } else {
                        messages::text("sales.returns.reports.manual").to_owned()
                    },
                    messages::money(&row.total.to_string()),
                    messages::datetime_dd_mm_yyyy(&row.created_at),
                ]
            })
            .collect();
        let automatic = rows.iter().filter(|row| row.return_type == "AUTOMATIC").count() as i64;
        let manual = rows.iter().filter(|row| row.return_type != "AUTOMATIC").count() as i64;
        let trailing = vec![messages::format_counts(
            messages::text("sales.returns.reports.automaticDManualD"),
            &[automatic, manual],
        )];
        let subtitle = format!(
            "{} {} · {}{}{}",
            messages::text("sales.returns.reports.generatedOn"),
            messages::today_dd_mm_yyyy(),
            messages::text("sales.returns.reports.total"),
            rows.len(),
            messages::text("sales.returns.reports.returns")
        );
        pdf::render_table(
            messages::text("sales.returns.reports.returnsReport"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        )
    }
}
