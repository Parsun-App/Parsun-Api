use crate::features::procurement::purchases::reporting::application::dto::model::purchase_return_report_model::{
    PurchaseReturnDocumentData, PurchaseReturnListRow,
};
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

pub struct PurchaseReturnPdfGenerator;

impl PurchaseReturnPdfGenerator {
    pub fn new() -> Self {
        Self
    }

    pub fn render_return(&self, data: &PurchaseReturnDocumentData) -> Vec<u8> {
        let header = &data.header;
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("procurement.purchases.reports.supplierDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(messages::text("procurement.purchases.reports.supplierLabel"), header.supplier_name.clone()),
                InfoItem::new(
                    messages::text("procurement.purchases.reports.taxId"),
                    if header.supplier_rif.trim().is_empty() { "-".to_owned() } else { header.supplier_rif.clone() },
                ),
            ]),
            DocBlock::SectionTitle(messages::text("procurement.purchases.reports.returnDetails").to_owned()),
            DocBlock::Table {
                columns: vec![
                    Column::new(messages::text("procurement.purchases.reports.code"), 2.0, Align::Center),
                    Column::new(messages::text("procurement.purchases.reports.description"), 4.0, Align::Left),
                    Column::new(messages::text("procurement.purchases.reports.quantity"), 1.5, Align::Center),
                    Column::new(messages::text("procurement.purchases.reports.unitCost"), 2.0, Align::Right),
                    Column::new(messages::text("procurement.purchases.reports.totalLabel"), 2.0, Align::Right),
                ],
                rows: data
                    .lines
                    .iter()
                    .map(|line| {
                        vec![
                            line.product_code.clone(),
                            line.product_name.clone(),
                            messages::decimal_es(line.quantity, 2),
                            messages::money(&line.unit_cost.to_string()),
                            messages::money(&line.subtotal.to_string()),
                        ]
                    })
                    .collect(),
            },
            DocBlock::Totals(vec![
                InfoItem::new(
                    messages::text("procurement.purchases.reports.returnType"),
                    if header.return_type == "AUTOMATIC" {
                        messages::text("procurement.purchases.reports.automatic").to_owned()
                    } else {
                        messages::text("procurement.purchases.reports.manual").to_owned()
                    },
                ),
                InfoItem::new(
                    messages::text("procurement.purchases.reports.totalLabelAlt"),
                    messages::money(&header.total.to_string()),
                ),
            ]),
        ];
        if !header.reason.trim().is_empty() {
            blocks.push(DocBlock::SectionTitle(messages::text("procurement.purchases.reports.reason").to_owned()));
            blocks.push(DocBlock::Text(header.reason.clone()));
        }
        let extra = vec![format!(
            "{}{}",
            messages::text("procurement.purchases.reports.purchaseNo"),
            header.purchase_number
        )];
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("procurement.purchases.reports.returnNo"),
                header.return_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("procurement.purchases.reports.dateLabel"),
                messages::datetime_dd_mm_yyyy(&header.created_at)
            ),
            right_extra: extra,
            blocks,
        };
        pdf::render_document(&spec)
    }

    pub fn render_returns_report(&self, rows: &[PurchaseReturnListRow]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("procurement.purchases.reports.returnNo"), 2.0, Align::Left),
            Column::new(messages::text("procurement.purchases.reports.purchaseNo"), 2.0, Align::Left),
            Column::new(messages::text("procurement.purchases.reports.supplier"), 3.0, Align::Left),
            Column::new(messages::text("procurement.purchases.reports.returnType"), 2.0, Align::Center),
            Column::new(messages::text("procurement.purchases.reports.totalLabel"), 2.0, Align::Right),
            Column::new(messages::text("procurement.purchases.reports.date"), 2.0, Align::Center),
        ];
        let data: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                vec![
                    row.return_number.clone(),
                    row.purchase_number.clone(),
                    row.supplier_name.clone(),
                    if row.return_type == "AUTOMATIC" {
                        messages::text("procurement.purchases.reports.automatic").to_owned()
                    } else {
                        messages::text("procurement.purchases.reports.manual").to_owned()
                    },
                    messages::money(&row.total.to_string()),
                    messages::datetime_dd_mm_yyyy(&row.created_at),
                ]
            })
            .collect();
        let automatic = rows.iter().filter(|row| row.return_type == "AUTOMATIC").count() as i64;
        let manual = rows.iter().filter(|row| row.return_type != "AUTOMATIC").count() as i64;
        let trailing = vec![messages::format_counts(
            messages::text("procurement.purchases.reports.automaticDManualD"),
            &[automatic, manual],
        )];
        let subtitle = format!(
            "{} {} · {}{}{}",
            messages::text("procurement.purchases.reports.generatedOn"),
            messages::today_dd_mm_yyyy(),
            messages::text("procurement.purchases.reports.total"),
            rows.len(),
            messages::text("procurement.purchases.reports.returns")
        );
        pdf::render_table(
            messages::text("procurement.purchases.reports.purchaseReturnsReport"),
            Some(&subtitle),
            &columns,
            &data,
            &trailing,
        )
    }
}
