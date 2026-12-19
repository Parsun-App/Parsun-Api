use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use app::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use app::features::inventory::warehouses::reporting::application::generate_movements_excel::use_case::generate_movements_excel_use_case::GenerateMovementsExcelUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_excel_port::MovementsExcelPort;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_report_repository_port::MovementsReportRepositoryPort;
use uuid::Uuid;

struct FakeRepository {
    items: Vec<MovementReportResponse>,
}

impl MovementsReportRepositoryPort for FakeRepository {
    async fn find_all_for_pdf(&self, _query: &MovementsPdfQuery) -> Result<Vec<MovementReportResponse>, ReportError> {
        Ok(self.items.clone())
    }
}

struct FakeExcel {
    received: Arc<Mutex<Vec<MovementReportResponse>>>,
}

impl MovementsExcelPort for FakeExcel {
    fn generate_excel(&self, items: &[MovementReportResponse]) -> Vec<u8> {
        self.received.lock().expect("lock").extend_from_slice(items);
        b"PK-movements".to_vec()
    }
}

#[tokio::test]
async fn delegates_items_to_excel_port() {
    let received = Arc::new(Mutex::new(Vec::new()));
    let use_case = GenerateMovementsExcelUseCase::new(
        FakeRepository {
            items: vec![MovementReportResponse {
                movement_id: Uuid::new_v4(),
                warehouse_name: "WH".into(),
                product_name: "Rice".into(),
                sku: "R-1".into(),
                movement_type: "ENTRY".into(),
                quantity: 5.0,
                previous_stock: 0.0,
                new_stock: 5.0,
                base_unit: "UNIT".into(),
                notes: None,
                created_at: "2026-01-01T10:00:00".into(),
            }],
        },
        FakeExcel {
            received: received.clone(),
        },
    );
    let bytes = use_case
        .execute(MovementsPdfQuery {
            warehouse_ids: Vec::new(),
            product_id: None,
            category_ids: Vec::new(),
            movement_types: Vec::new(),
            date_from: None,
            date_to: None,
        })
        .await
        .expect("excel");
    assert_eq!(bytes, b"PK-movements");
    assert_eq!(received.lock().expect("lock").len(), 1);
}
