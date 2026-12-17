use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use app::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use app::features::inventory::warehouses::reporting::application::generate_catalog_pdf::use_case::generate_catalog_pdf_use_case::GenerateCatalogPdfUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_pdf_port::CatalogPdfPort;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use app::shared::dto::PageResponse;
use uuid::Uuid;

#[derive(Clone)]
struct FakeRepository {
    query: Arc<Mutex<Option<CatalogReportQuery>>>,
    items: Vec<CatalogReportResponse>,
    fail: bool,
}

impl CatalogReportRepositoryPort for FakeRepository {
    async fn find_catalog(
        &self,
        query: &CatalogReportQuery,
    ) -> Result<PageResponse<CatalogReportResponse>, ReportError> {
        *self.query.lock().expect("lock") = Some(query.clone());
        if self.fail {
            return Err(ReportError::Infrastructure("repo failed".into()));
        }
        Ok(PageResponse::new(
            self.items.clone(),
            self.items.len() as i64,
            query.size,
            query.page,
        ))
    }

    async fn find_all_for_excel(&self, _query: &CatalogPdfQuery) -> Result<Vec<CatalogReportResponse>, ReportError> {
        Ok(Vec::new())
    }
}

#[derive(Clone)]
struct FakePdf {
    received: Arc<Mutex<Vec<CatalogReportResponse>>>,
    fail: bool,
}

impl CatalogPdfPort for FakePdf {
    fn generate_pdf(&self, items: &[CatalogReportResponse]) -> Vec<u8> {
        self.received.lock().expect("lock").extend_from_slice(items);
        if self.fail {
            return Vec::new();
        }
        b"%PDF-test".to_vec()
    }
}

fn item(name: &str) -> CatalogReportResponse {
    CatalogReportResponse {
        product_id: Uuid::new_v4(),
        product_name: name.into(),
        sku: "SKU-1".into(),
        category_id: Uuid::new_v4(),
        category_name: "Cat".into(),
        composite: false,
        warehouse_id: Uuid::new_v4(),
        warehouse_name: "WH".into(),
        quantity: 5.0,
        base_unit: "UNIT".into(),
        active: true,
    }
}

#[tokio::test]
async fn loads_all_catalog_items_and_generates_pdf() {
    let query_slot = Arc::new(Mutex::new(None));
    let repository = FakeRepository {
        query: query_slot.clone(),
        items: vec![item("Rice")],
        fail: false,
    };
    let received = Arc::new(Mutex::new(Vec::new()));
    let use_case = GenerateCatalogPdfUseCase::new(
        repository,
        FakePdf {
            received: received.clone(),
            fail: false,
        },
    );
    let warehouse_id = Uuid::new_v4();
    let bytes = use_case
        .execute(CatalogPdfQuery {
            search: Some("rice".into()),
            category_id: None,
            warehouse_id: Some(warehouse_id),
            composite: Some(false),
            with_stock: Some(true),
            low_stock: None,
        })
        .await
        .expect("pdf");
    assert_eq!(bytes, b"%PDF-test");
    let query = query_slot.lock().expect("lock").clone().expect("query");
    assert_eq!(query.page, 0);
    assert_eq!(query.size, 10000);
    assert_eq!(query.search.as_deref(), Some("rice"));
    assert_eq!(query.warehouse_id, Some(warehouse_id));
    assert_eq!(query.composite, Some(false));
    assert_eq!(query.with_stock, Some(true));
    assert_eq!(received.lock().expect("lock").len(), 1);
}

#[tokio::test]
async fn propagates_repository_errors() {
    let use_case = GenerateCatalogPdfUseCase::new(
        FakeRepository {
            query: Arc::new(Mutex::new(None)),
            items: Vec::new(),
            fail: true,
        },
        FakePdf {
            received: Arc::new(Mutex::new(Vec::new())),
            fail: false,
        },
    );
    let error = use_case
        .execute(CatalogPdfQuery {
            search: None,
            category_id: None,
            warehouse_id: None,
            composite: None,
            with_stock: None,
            low_stock: None,
        })
        .await
        .expect_err("error");
    assert!(matches!(error, ReportError::Infrastructure(_)));
}
