use app::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_pdf_port::CatalogPdfPort;
use app::features::inventory::warehouses::reporting::infrastructure::pdf::catalog_pdf_generator::CatalogPdfGenerator;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::pdf::pdf_text;

fn item(name: &str, composite: bool, active: bool, quantity: f64) -> CatalogReportResponse {
    CatalogReportResponse {
        product_id: Uuid::new_v4(),
        product_name: name.into(),
        sku: "SKU-1".into(),
        category_id: Uuid::new_v4(),
        category_name: "Alimentos".into(),
        composite,
        warehouse_id: Uuid::new_v4(),
        warehouse_name: "Almacén Central".into(),
        quantity,
        base_unit: "UNIT".into(),
        active,
    }
}

#[laravel::test]
async fn renders_catalog_pdf_with_product_rows_and_labels(_app: Application) {
    let generator = CatalogPdfGenerator::new();
    let bytes = generator.generate_pdf(&[item("Harina", true, true, 5.0), item("Jugo", false, false, 0.0)]);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Productos"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Jugo"));
    assert!(text.contains("SKU-1"));
    assert!(text.contains("Alimentos"));
    assert!(text.contains("Almac") && text.contains("Central"));
    assert!(text.contains("Compuesto"));
    assert!(text.contains("Simple"));
    assert!(text.contains("Activo"));
    assert!(text.contains("Inactivo"));
}

#[laravel::test]
async fn renders_empty_catalog_pdf(_app: Application) {
    let bytes = CatalogPdfGenerator::new().generate_pdf(&[]);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Productos"));
}
