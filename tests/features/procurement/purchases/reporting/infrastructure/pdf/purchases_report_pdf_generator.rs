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
async fn generates_purchase_report_pdf(_app: Application) {
    let rows = vec![row("PUR-2026-00001", "DRAFT"), row("PUR-2026-00002", "CONFIRMED")];

    let pdf = PurchasesReportPdfGenerator::new()
        .generate_pdf(&rows)
        .expect("purchase pdf");
    assert!(pdf.starts_with(b"%PDF-1."));
    let text = pdf_text(&pdf);
    assert!(text.contains("Reporte de Compras"));
    assert!(text.contains("PUR-2026-00001"));
    assert!(text.contains("Proveedor Uno"));
    assert!(text.contains("Total de Compras: 2"));

    with_locale("en".to_owned(), async {
        let english = PurchasesReportPdfGenerator::new()
            .generate_pdf(&rows)
            .expect("english pdf");
        let text = pdf_text(&english);
        assert!(text.contains("Purchases report"));
        assert!(text.contains("Total purchases: 2"));
    })
    .await;
}
