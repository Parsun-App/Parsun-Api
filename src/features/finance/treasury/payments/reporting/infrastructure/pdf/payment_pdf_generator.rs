use crate::features::finance::treasury::payments::reporting::application::dto::model::payment_report_data::PaymentReportData;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, DocBlock, DocumentSpec, InfoItem};

pub struct PaymentPdfGenerator;

impl PaymentPdfGenerator {
    pub fn generate_payment_pdf(payment: &PaymentReportData) -> Vec<u8> {
        let mut blocks = vec![
            DocBlock::SectionTitle(messages::text("finance.treasury.payments.reports.paymentDetails").to_owned()),
            DocBlock::InfoGrid(vec![
                InfoItem::new(
                    messages::text("finance.treasury.payments.reports.statusLabel"),
                    if payment.status.trim().is_empty() {
                        "-".to_owned()
                    } else {
                        messages::code(&payment.status)
                    },
                ),
                InfoItem::new(
                    messages::text("finance.treasury.payments.reports.amountLabel"),
                    format!("$ {}", messages::decimal_es(payment.amount, 2)),
                ),
                InfoItem::new(
                    messages::text("finance.treasury.payments.reports.reference"),
                    payment.reference_number.clone().unwrap_or_else(|| "-".to_owned()),
                ),
                InfoItem::new(
                    messages::text("finance.treasury.payments.reports.statusLabel"),
                    if payment.status.trim().is_empty() {
                        "-".to_owned()
                    } else {
                        messages::code(&payment.status)
                    },
                ),
            ]),
        ];
        if let Some(notes) = payment.notes.as_ref().filter(|value| !value.trim().is_empty()) {
            blocks.push(DocBlock::SectionTitle(
                messages::text("finance.treasury.payments.reports.notes").to_owned(),
            ));
            blocks.push(DocBlock::Text(notes.clone()));
        }
        let spec = DocumentSpec {
            right_title: format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.paymentNoLabel"),
                payment.payment_number
            ),
            right_subtitle: format!(
                "{}{}",
                messages::text("finance.treasury.payments.reports.date"),
                messages::datetime_dd_mm_yyyy(&payment.created_at)
            ),
            right_extra: vec![],
            blocks,
        };
        pdf::render_document(&spec)
    }
}
