use app::features::procurement::purchases::reporting::application::{
    dto::model::{
        purchase_inventory_report_data::{PurchaseInventoryReportData, PurchaseInventoryReportTotals},
        purchase_inventory_report_filter::PurchaseInventoryGroupBy,
        purchase_inventory_report_row::PurchaseInventoryReportRow,
    },
    ports::out::purchase_inventory_report_pdf_port::PurchaseInventoryReportPdfPort,
};
use app::features::procurement::purchases::reporting::infrastructure::pdf::purchase_inventory_report_pdf_generator::PurchaseInventoryReportPdfGenerator;
use laravel::testing::prelude::*;

use crate::support::pdf::pdf_text;

#[laravel::test]
async fn generates_inventory_report_pdf_with_rows_and_totals(_app: Application) {
    let data = PurchaseInventoryReportData {
        rows: vec![PurchaseInventoryReportRow {
            product_code: "P-001".into(),
            product_name: "Harina".into(),
            category_name: "Alimentos".into(),
            warehouse_name: "Principal".into(),
            stock: 12.0,
            minimum_stock: 5.0,
            manufacturing: 1.0,
            sent: 2.0,
            receiving: 3.0,
            confirmed: 4.0,
            returned: 0.0,
        }],
        totals: PurchaseInventoryReportTotals {
            stock: 12.0,
            minimum_stock: 5.0,
            manufacturing: 1.0,
            sent: 2.0,
            receiving: 3.0,
            confirmed: 4.0,
            returned: 0.0,
        },
    };

    let bytes = PurchaseInventoryReportPdfGenerator::new()
        .generate_pdf(&data, PurchaseInventoryGroupBy::Warehouse)
        .expect("pdf");
    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Inventario y Compras"));
    assert!(text.contains("P-001"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Alimentos"));
    assert!(text.contains("Principal"));
}

#[laravel::test]
async fn groups_by_product_when_requested(_app: Application) {
    let row = |warehouse: &str, stock: f64| PurchaseInventoryReportRow {
        product_code: "P-001".into(),
        product_name: "Harina".into(),
        category_name: "Alimentos".into(),
        warehouse_name: warehouse.into(),
        stock,
        minimum_stock: 5.0,
        manufacturing: 1.0,
        sent: 2.0,
        receiving: 3.0,
        confirmed: 4.0,
        returned: 0.0,
    };
    let data = PurchaseInventoryReportData {
        rows: vec![row("Principal", 12.0), row("Secundario", 4.0)],
        totals: PurchaseInventoryReportTotals {
            stock: 16.0,
            minimum_stock: 10.0,
            manufacturing: 2.0,
            sent: 4.0,
            receiving: 6.0,
            confirmed: 8.0,
            returned: 0.0,
        },
    };
    let bytes = PurchaseInventoryReportPdfGenerator::new()
        .generate_pdf(&data, PurchaseInventoryGroupBy::Product)
        .expect("pdf");
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Inventario y Compras"));
    assert!(text.contains("P-001"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Alimentos"));
    assert!(text.contains("Principal"));
    assert!(text.contains("Secundario"));
    assert!(text.contains("TOTAL"));
}
