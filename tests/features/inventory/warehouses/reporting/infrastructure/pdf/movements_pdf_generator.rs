use app::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_pdf_port::MovementsPdfPort;
use app::features::inventory::warehouses::reporting::infrastructure::pdf::movements_pdf_generator::MovementsPdfGenerator;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::pdf::pdf_text;

#[laravel::test]
async fn renders_movements_pdf_with_dates_quantities_and_notes(_app: Application) {
    let bytes = MovementsPdfGenerator::new().generate_pdf(&[MovementReportResponse {
        movement_id: Uuid::new_v4(),
        warehouse_name: "Almacén Central".into(),
        product_name: "Harina".into(),
        sku: "H-1".into(),
        movement_type: "ENTRY".into(),
        quantity: 10.0,
        previous_stock: 0.0,
        new_stock: 10.0,
        base_unit: "UNIT".into(),
        notes: Some("Carga inicial".into()),
        created_at: "2026-01-02T15:30:00".into(),
    }]);
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("Historial de Movimientos"));
    assert!(text.contains("Almac") && text.contains("Central"));
    assert!(text.contains("Harina"));
    assert!(text.contains("H-1"));
    assert!(text.contains("Entrada"));
    assert!(text.contains("02/01/2026"));
    assert!(text.contains("Carga inicial"));
}
