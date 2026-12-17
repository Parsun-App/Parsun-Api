use app::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_excel_port::MovementsExcelPort;
use app::features::inventory::warehouses::reporting::infrastructure::excel::movements_excel_generator::MovementsExcelGenerator;
use uuid::Uuid;

#[test]
fn generates_valid_movements_xlsx_workbook() {
    let bytes = MovementsExcelGenerator::new().generate_excel(&[MovementReportResponse {
        movement_id: Uuid::new_v4(),
        warehouse_name: "Central".into(),
        product_name: "Harina".into(),
        sku: "H-1".into(),
        movement_type: "ENTRY".into(),
        quantity: 5.0,
        previous_stock: 0.0,
        new_stock: 5.0,
        base_unit: "UNIT".into(),
        notes: None,
        created_at: "2026-01-01T10:00:00".into(),
    }]);
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(bytes.len() > 100);
}
