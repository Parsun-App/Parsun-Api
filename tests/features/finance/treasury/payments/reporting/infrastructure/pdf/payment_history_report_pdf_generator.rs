use crate::support::pdf::pdf_text;
use app::features::finance::treasury::payments::reporting::infrastructure::pdf::payment_history_report_pdf_generator::PaymentHistoryReportPdfGenerator;
use laravel::testing::prelude::*;

#[laravel::test]
async fn renders_payment_history_pdf_with_empty_filters(_app: Application) {
    let bytes = PaymentHistoryReportPdfGenerator::generate(None, None, None, None, None)
        .await
        .expect("pdf");
    assert!(bytes.starts_with(b"%PDF"));
    let text = pdf_text(&bytes);
    assert!(!text.is_empty());
}
