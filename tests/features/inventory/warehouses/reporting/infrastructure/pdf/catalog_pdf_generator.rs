use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogGroupBy;
use app::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_pdf_port::CatalogPdfPort;
use app::features::inventory::warehouses::reporting::infrastructure::pdf::catalog_pdf_generator::CatalogPdfGenerator;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::pdf::pdf_text;

fn item(
    product_id: Uuid,
    warehouse: &str,
    name: &str,
    composite: bool,
    quantity: f64,
) -> CatalogReportResponse {
    CatalogReportResponse {
        product_id,
        product_name: name.into(),
        sku: "SKU-1".into(),
        category_id: Uuid::new_v4(),
        category_name: "Alimentos".into(),
        composite,
        warehouse_id: Uuid::new_v4(),
        warehouse_name: warehouse.into(),
        quantity,
        base_unit: "UNIT".into(),
        active: true,
    }
}

#[laravel::test]
async fn renders_catalog_pdf_grouped_by_product_with_warehouses_and_no_status(_app: Application) {
    let harina_id = Uuid::new_v4();
    let jugo_id = Uuid::new_v4();
    let generator = CatalogPdfGenerator::new();
    let bytes = generator.generate_pdf(&[
        item(harina_id, "Almacén Central", "Harina", true, 5.0),
        item(harina_id, "Sucursal", "Harina", true, 3.0),
        item(jugo_id, "Almacén Central", "Jugo", false, 0.0),
    ], CatalogGroupBy::Product);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Productos"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Jugo"));
    assert!(text.contains("SKU-1"));
    assert!(text.contains("Alimentos"));
    assert!(text.contains("Almac"));
    assert!(text.contains("Central"));
    assert!(text.contains("Sucursal"));
    assert!(text.contains("Total"));
    assert!(text.contains("8,00"));
    assert!(!text.contains("(u)"));
    assert!(!text.contains("Activo"));
    assert!(!text.contains("Inactivo"));
    assert!(!text.contains("Estado"));
    assert!(!text.contains("Tipo"));
    let harina_pos = text.find("Harina").expect("harina");
    let first_warehouse_pos = text.find("Central").expect("warehouse");
    let jugo_pos = text.find("Jugo").expect("jugo");
    assert!(harina_pos < first_warehouse_pos);
    assert!(first_warehouse_pos < jugo_pos);
    assert_eq!(text.matches("Almac").count(), 4);
}

#[laravel::test]
async fn renders_empty_catalog_pdf(_app: Application) {
    let bytes = CatalogPdfGenerator::new().generate_pdf(&[], CatalogGroupBy::Warehouse);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Productos"));
}

#[laravel::test]
async fn renders_catalog_pdf_grouped_by_warehouse_by_default(_app: Application) {
    let harina_id = Uuid::new_v4();
    let jugo_id = Uuid::new_v4();
    let generator = CatalogPdfGenerator::new();
    let bytes = generator.generate_pdf(&[
        item(harina_id, "Almacén Central", "Harina", true, 5.0),
        item(jugo_id, "Sucursal", "Jugo", false, 0.0),
    ], CatalogGroupBy::Warehouse);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Productos"));
    assert!(text.contains("Almac"));
    assert!(text.contains("Central"));
    assert!(text.contains("Sucursal"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Jugo"));
    assert!(text.contains("SKU-1"));
    assert!(text.contains("Alimentos"));
    assert!(text.contains("Producto"));
    assert!(text.contains("Categor"));
    assert!(!text.contains("Tipo"));
    assert!(text.contains("5,00"));
    assert!(!text.contains("(u)"));
    let central_pos = text.find("Central").expect("central");
    let sucursal_pos = text.find("Sucursal").expect("sucursal");
    assert!(central_pos < sucursal_pos);
}
