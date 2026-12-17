use crate::support::pdf::pdf_text;
use app::features::finance::treasury::payments::reporting::application::dto::model::payment_report_data::PaymentReportData;
use app::features::finance::treasury::payments::reporting::infrastructure::pdf::payment_pdf_generator::PaymentPdfGenerator;
use uuid::Uuid;

#[test]
fn renders_payment_pdf_with_number_amount_and_reference() {
    let data = PaymentReportData {
        id: Uuid::new_v4(),
        payment_number: "PAY-2026-0001".into(),
        amount: 120.5,
        reference_number: Some("REF-99".into()),
        notes: Some("Pago de factura".into()),
        status: "APPLIED".into(),
        created_at: "2026-12-16T10:15:00".into(),
    };
    let bytes = PaymentPdfGenerator::generate_payment_pdf(&data);
    assert!(bytes.starts_with(b"%PDF"));
    let text = pdf_text(&bytes);
    assert!(text.contains("PAY-2026-0001"));
    assert!(text.contains("REF-99"));
    assert!(text.contains("Pago de factura"));
}
