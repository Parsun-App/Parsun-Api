use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_data::PurchaseReportData;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_pdf_port::PurchasePdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};

#[derive(Clone, Default)]
pub struct PurchasePdfGenerator;
impl PurchasePdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl PurchasePdfPort for PurchasePdfGenerator {
    fn generate_pdf(&self, data: &PurchaseReportData) -> Result<Vec<u8>, PurchaseError> {
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("procurement.purchases.reports.supplierDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(
                    messages::text("procurement.purchases.reports.supplier"),
                    data.supplier_name.clone(),
                ),
                InfoItem::new(
                    messages::text("procurement.purchases.reports.taxId"),
                    data.supplier_rif.clone(),
                ),
            ]),
            DocBlock::SectionTitle(messages::text("procurement.purchases.reports.purchaseDetails").to_owned()),
            DocBlock::Table {
                columns: vec![
                    Column::new(messages::text("procurement.purchases.reports.code"), 2.0, Align::Center),
                    Column::new(
                        messages::text("procurement.purchases.reports.description"),
                        4.0,
                        Align::Left,
                    ),
                    Column::new(
                        messages::text("procurement.purchases.reports.quantity"),
                        2.0,
                        Align::Center,
                    ),
                    Column::new(
                        messages::text("procurement.purchases.reports.unitCost"),
                        2.0,
                        Align::Right,
                    ),
                    Column::new(messages::text("procurement.purchases.reports.total"), 2.0, Align::Right),
                ],
                rows: data
                    .lines
                    .iter()
                    .map(|line| {
                        vec![
                            line.product_code.clone(),
                            line.product_name.clone(),
                            format!("{}", messages::decimal_es(line.quantity, 2)),
                            format!("$ {}", messages::decimal_es(line.unit_cost, 2)),
                            format!("$ {}", messages::decimal_es(line.subtotal, 2)),
                        ]
                    })
                    .collect(),
            },
            DocBlock::Totals(vec![InfoItem::new(
                messages::text("procurement.purchases.reports.subtotal"),
                format!("$ {}", messages::decimal_es(data.subtotal, 2)),
            )]),
        ];
        if let Some(notes) = data.notes.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(
                messages::text("procurement.purchases.reports.notes").to_owned(),
            ));
            blocks.push(DocBlock::Text(notes.clone()));
        }
        if data.status == "CANCELLED" {
            if let Some(reason) = data.cancelled_reason.as_ref().filter(|value| !value.trim().is_empty()) {
                blocks.push(DocBlock::SectionTitle(
                    messages::text("procurement.purchases.reports.cancellationReason").to_owned(),
                ));
                blocks.push(DocBlock::Text(reason.clone()));
            }
        }
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("procurement.purchases.reports.purchaseNo"),
                data.purchase_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("procurement.purchases.reports.date"),
                messages::datetime_dd_mm_yyyy(&data.created_at)
            ),
            right_extra: vec![],
            blocks,
        };
        Ok(pdf::render_document(&spec))
    }
}
