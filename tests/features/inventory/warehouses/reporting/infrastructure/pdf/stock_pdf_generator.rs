use app::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockGroupBy;
use app::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use app::features::inventory::warehouses::reporting::application::ports::out::stock_pdf_port::StockPdfPort;
use app::features::inventory::warehouses::reporting::infrastructure::pdf::stock_pdf_generator::StockPdfGenerator;
use laravel::testing::prelude::*;

use crate::support::pdf::pdf_text;

#[laravel::test]
async fn renders_stock_pdf_with_rows_and_statuses(_app: Application) {
    let items = [
        StockReportResponse {
            warehouse_name: "Almacén Central".into(),
            product_name: "Harina".into(),
            sku: "H-1".into(),
            category_name: "Alimentos".into(),
            quantity: 5.0,
            purchase_price: 2.0,
            base_unit: "UNIT".into(),
            status: "IN_STOCK".into(),
        },
        StockReportResponse {
            warehouse_name: "Almacén Central".into(),
            product_name: "Jugo".into(),
            sku: "J-1".into(),
            category_name: "Bebidas".into(),
            quantity: 0.0,
            purchase_price: 2.0,
            base_unit: "L".into(),
            status: "OUT_OF_STOCK".into(),
        },
    ];
    let bytes = StockPdfGenerator::new().generate_pdf(&items, StockGroupBy::Warehouse);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Stock de Almacenes"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Jugo"));
    assert!(text.contains("Almac") && text.contains("Central"));
    assert!(text.contains("Producto"));
    assert!(!text.contains("Estado"));
    assert!(text.contains("5,00"));
    assert!(text.contains("0,00"));
    assert!(text.contains("$ 2,00"));
    assert!(text.contains("$ 10,00"));

    let product_bytes = StockPdfGenerator::new().generate_pdf(&items, StockGroupBy::Product);
    let product_text = pdf_text(&product_bytes);
    assert!(product_text.contains("Harina"));
    assert!(product_text.contains("Alimentos"));
    assert!(product_text.contains("H-1"));
    assert!(product_text.contains("Jugo"));
    assert!(product_text.contains("Bebidas"));
    assert!(product_text.contains("Total"));
    assert!(product_text.contains("5,00"));
}
