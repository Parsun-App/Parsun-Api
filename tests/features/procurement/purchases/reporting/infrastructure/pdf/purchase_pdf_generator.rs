use app::features::procurement::purchases::reporting::application::{
    dto::model::purchase_report_data::{PurchaseReportData, PurchaseReportLine},
    ports::out::purchase_pdf_port::PurchasePdfPort,
};
use app::features::procurement::purchases::reporting::infrastructure::pdf::purchase_pdf_generator::PurchasePdfGenerator;
use uuid::Uuid;

use crate::support::pdf::pdf_text;

#[test]
fn generates_purchase_pdf_with_supplier_lines_notes_and_cancellation_reason() {
    let data = PurchaseReportData {
        id: Uuid::new_v4(),
        purchase_number: "PUR-2026-00001".into(),
        supplier_name: "Proveedor Uno".into(),
        supplier_rif: "J-12345678-9".into(),
        status: "CANCELLED".into(),
        notes: Some("Notas de compra".into()),
        cancelled_reason: Some("Cancelada por proveedor".into()),
        created_at: "2026-12-01T10:30:00".into(),
        subtotal: 40.0,
        lines: vec![PurchaseReportLine {
            product_code: "P-001".into(),
            product_name: "Harina".into(),
            quantity: 4.0,
            unit_cost: 10.0,
            subtotal: 40.0,
            sell_by_lot: false,
            lot_type: None,
            units_per_lot: None,
            base_quantity: 4.0,
        }],
    };

    let bytes = PurchasePdfGenerator::new().generate_pdf(&data).expect("pdf");
    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("PUR-2026-00001"));
    assert!(text.contains("Proveedor Uno"));
    assert!(text.contains("J-12345678-9"));
    assert!(text.contains("P-001"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Notas de compra"));
    assert!(text.contains("Cancelada por proveedor"));
}
