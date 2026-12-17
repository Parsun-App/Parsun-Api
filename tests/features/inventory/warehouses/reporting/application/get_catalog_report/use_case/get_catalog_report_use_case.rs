use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use app::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use app::features::inventory::warehouses::reporting::application::get_catalog_report::use_case::get_catalog_report_use_case::GetCatalogReportUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use app::shared::dto::PageResponse;
use uuid::Uuid;

#[derive(Clone)]
struct FakeCatalogRepository {
    calls: Arc<Mutex<Vec<String>>>,
    fail: bool,
}

impl CatalogReportRepositoryPort for FakeCatalogRepository {
    async fn find_catalog(
        &self,
        query: &CatalogReportQuery,
    ) -> Result<PageResponse<CatalogReportResponse>, ReportError> {
        self.calls.lock().expect("lock").push(format!(
            "{}:{}:{}",
            query.page,
            query.size,
            query.search.clone().unwrap_or_default()
        ));
        if self.fail {
            return Err(ReportError::Infrastructure("failed".into()));
        }
        Ok(PageResponse::new(
            vec![CatalogReportResponse {
                product_id: Uuid::new_v4(),
                product_name: "Product".into(),
                sku: "SKU".into(),
                category_id: Uuid::new_v4(),
                category_name: "Cat".into(),
                composite: false,
                warehouse_id: Uuid::new_v4(),
                warehouse_name: "WH".into(),
                quantity: 4.0,
                base_unit: "UNIT".into(),
                active: true,
            }],
            1,
            query.size,
            query.page,
        ))
    }

    async fn find_all_for_excel(&self, _query: &CatalogPdfQuery) -> Result<Vec<CatalogReportResponse>, ReportError> {
        Ok(Vec::new())
    }
}

#[tokio::test]
async fn delegates_catalog_query_to_repository() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let use_case = GetCatalogReportUseCase::new(FakeCatalogRepository {
        calls: calls.clone(),
        fail: false,
    });
    let query = CatalogReportQuery {
        search: Some("rice".into()),
        category_ids: vec![],
        warehouse_ids: vec![],
        composite: None,
        with_stock: Some(true),
        low_stock: None,
        page: 2,
        size: 5,
    };
    let response = use_case.execute(query).await.expect("report");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.number, 2);
    assert_eq!(response.size, 5);
    assert_eq!(calls.lock().expect("lock").as_slice(), &["2:5:rice".to_owned()]);
}

#[tokio::test]
async fn propagates_repository_errors() {
    let use_case = GetCatalogReportUseCase::new(FakeCatalogRepository {
        calls: Arc::new(Mutex::new(Vec::new())),
        fail: true,
    });
    let error = use_case
        .execute(CatalogReportQuery {
            search: None,
            category_ids: vec![],
            warehouse_ids: vec![],
            composite: None,
            with_stock: None,
            low_stock: None,
            page: 0,
            size: 20,
        })
        .await
        .expect_err("error");
    assert!(matches!(error, ReportError::Infrastructure(_)));
}
