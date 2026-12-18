use app::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::StockGroupBy;
use app::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use app::features::inventory::warehouses::reporting::application::ports::out::stock_excel_port::StockExcelPort;
use app::features::inventory::warehouses::reporting::infrastructure::excel::stock_excel_generator::StockExcelGenerator;

#[test]
fn generates_valid_stock_xlsx_workbook() {
    let bytes = StockExcelGenerator::new().generate_excel(
        &[StockReportResponse {
            warehouse_name: "Central".into(),
            product_name: "Harina".into(),
            sku: "H-1".into(),
            category_name: "Alimentos".into(),
            quantity: 5.0,
            purchase_price: 2.0,
            base_unit: "UNIT".into(),
            status: "IN_STOCK".into(),
        }],
        StockGroupBy::Warehouse,
    );
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(bytes.len() > 100);
}
