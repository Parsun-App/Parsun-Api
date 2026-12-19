use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use app::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use app::features::inventory::warehouses::reporting::application::generate_movements_pdf::use_case::generate_movements_pdf_use_case::GenerateMovementsPdfUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_pdf_port::MovementsPdfPort;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_report_repository_port::MovementsReportRepositoryPort;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use uuid::Uuid;

struct FakeRepository {
    items: Vec<MovementReportResponse>,
    fail: bool,
    query: Arc<Mutex<Option<MovementsPdfQuery>>>,
}

impl MovementsReportRepositoryPort for FakeRepository {
    async fn find_all_for_pdf(&self, query: &MovementsPdfQuery) -> Result<Vec<MovementReportResponse>, ReportError> {
        *self.query.lock().expect("lock") = Some(query.clone());
        if self.fail {
            return Err(ReportError::Infrastructure("repo failed".into()));
        }
        Ok(self.items.clone())
    }
}

struct FakePdf {
    received: Arc<Mutex<Vec<MovementReportResponse>>>,
}

impl MovementsPdfPort for FakePdf {
    fn generate_pdf(&self, items: &[MovementReportResponse]) -> Vec<u8> {
        self.received.lock().expect("lock").extend_from_slice(items);
        b"%PDF-movements".to_vec()
    }
}

fn item() -> MovementReportResponse {
    MovementReportResponse {
        movement_id: Uuid::new_v4(),
        warehouse_name: "WH".into(),
        product_name: "Rice".into(),
        sku: "R-1".into(),
        movement_type: "ENTRY".into(),
        quantity: 5.0,
        previous_stock: 0.0,
        new_stock: 5.0,
        base_unit: "UNIT".into(),
        notes: Some("note".into()),
        created_at: "2026-01-01T10:00:00".into(),
    }
}

#[tokio::test]
async fn delegates_query_and_items() {
    let query = Arc::new(Mutex::new(None));
    let received = Arc::new(Mutex::new(Vec::new()));
    let use_case = GenerateMovementsPdfUseCase::new(
        FakeRepository {
            items: vec![item()],
            fail: false,
            query: query.clone(),
        },
        FakePdf {
            received: received.clone(),
        },
    );
    let bytes = use_case
        .execute(MovementsPdfQuery {
            warehouse_ids: Vec::new(),
            product_id: None,
            category_ids: Vec::new(),
            movement_types: vec![MovementType::Entry],
            date_from: Some("2026-01-01".into()),
            date_to: Some("2026-01-31".into()),
        })
        .await
        .expect("pdf");
    assert_eq!(bytes, b"%PDF-movements");
    assert_eq!(received.lock().expect("lock").len(), 1);
    let saved = query.lock().expect("lock").clone().expect("query");
    assert_eq!(saved.movement_types, vec![MovementType::Entry]);
    assert_eq!(saved.date_from.as_deref(), Some("2026-01-01"));

    let use_case = GenerateMovementsPdfUseCase::new(
        FakeRepository {
            items: Vec::new(),
            fail: true,
            query: Arc::new(Mutex::new(None)),
        },
        FakePdf {
            received: Arc::new(Mutex::new(Vec::new())),
        },
    );
    let error = use_case
        .execute(MovementsPdfQuery {
            warehouse_ids: Vec::new(),
            product_id: None,
            category_ids: Vec::new(),
            movement_types: Vec::new(),
            date_from: None,
            date_to: None,
        })
        .await
        .expect_err("error");
    assert!(matches!(error, ReportError::Infrastructure(_)));
}
