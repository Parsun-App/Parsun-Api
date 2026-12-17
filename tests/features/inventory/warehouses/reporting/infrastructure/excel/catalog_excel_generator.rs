use app::features::inventory::warehouses::reporting::application::dto::response::catalog_excel_row::CatalogExcelRow;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_excel_port::CatalogExcelPort;
use app::features::inventory::warehouses::reporting::infrastructure::excel::catalog_excel_generator::CatalogExcelGenerator;

#[test]
fn generates_valid_xlsx_workbook() {
    let bytes = CatalogExcelGenerator::new().generate_excel(&[
        CatalogExcelRow {
            product_name: "Harina".into(),
            sku: "H-1".into(),
            category_name: "Alimentos".into(),
            composite: false,
            total_stock: 5.0,
            active: true,
        },
        CatalogExcelRow {
            product_name: "Kit".into(),
            sku: "K-1".into(),
            category_name: "Alimentos".into(),
            composite: true,
            total_stock: 2.0,
            active: false,
        },
    ]);
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(bytes.len() > 100);
    let empty = CatalogExcelGenerator::new().generate_excel(&[]);
    assert!(empty.starts_with(b"PK\x03\x04"));
}
