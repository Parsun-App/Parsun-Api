use app::features::procurement::purchases::reporting::application::{
    dto::model::purchase_report_row::PurchaseReportRow, ports::out::purchases_report_pdf_port::PurchasesReportPdfPort,
};
use app::features::procurement::purchases::reporting::infrastructure::pdf::purchases_report_pdf_generator::PurchasesReportPdfGenerator;
use app::shared::infrastructure::i18n::with_locale;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::pdf::pdf_text;

fn row(number: &str, status: &str) -> PurchaseReportRow {
    PurchaseReportRow {
        id: Uuid::new_v4(),
        purchase_number: number.into(),
        supplier_name: "Proveedor Uno".into(),
        status: status.into(),
        subtotal: 1234.5,
        created_at: "2026-12-16T14:30:00".into(),
    }
}

#[laravel::test]
async fn generates_simple_and_detailed_purchase_report_pdfs(_app: Application) {
    let rows = vec![row("PUR-2026-00001", "DRAFT"), row("PUR-2026-00002", "CONFIRMED")];

    let simple = PurchasesReportPdfGenerator::new()
        .generate_pdf(&rows, "simple")
        .expect("simple pdf");
    assert!(simple.starts_with(b"%PDF-1."));
    let simple_text = pdf_text(&simple);
    assert!(simple_text.contains("Reporte de Compras"));
    assert!(simple_text.contains("PUR-2026-00001"));
    assert!(simple_text.contains("Proveedor Uno"));
    assert!(simple_text.contains("Total de Compras: 2"));

    let detailed = PurchasesReportPdfGenerator::new()
        .generate_pdf(&rows, "detailed")
        .expect("detailed pdf");
    let detailed_text = pdf_text(&detailed);
    assert!(detailed_text.contains("Borrador"));
    assert!(detailed_text.contains("Confirmado"));
    assert!(detailed_text.contains("Detallado"));

    with_locale("en".to_owned(), async {
        let english = PurchasesReportPdfGenerator::new()
            .generate_pdf(&rows, "simple")
            .expect("english pdf");
        let text = pdf_text(&english);
        assert!(text.contains("Purchases report"));
        assert!(text.contains("Total purchases: 2"));
    })
    .await;
}
