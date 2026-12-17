use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_pdf_query::CatalogPdfQuery;
use app::features::inventory::warehouses::reporting::application::dto::query::model::catalog_report_query::CatalogReportQuery;
use app::features::inventory::warehouses::reporting::application::dto::response::catalog_excel_row::CatalogExcelRow;
use app::features::inventory::warehouses::reporting::application::dto::response::catalog_report_response::CatalogReportResponse;
use app::features::inventory::warehouses::reporting::application::generate_catalog_excel::use_case::generate_catalog_excel_use_case::GenerateCatalogExcelUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_excel_port::CatalogExcelPort;
use app::features::inventory::warehouses::reporting::application::ports::out::catalog_report_repository_port::CatalogReportRepositoryPort;
use app::shared::dto::PageResponse;
use uuid::Uuid;

struct FakeRepository {
    items: Vec<CatalogReportResponse>,
    query: Arc<Mutex<Option<CatalogPdfQuery>>>,
}

impl CatalogReportRepositoryPort for FakeRepository {
    async fn find_catalog(
        &self,
        _query: &CatalogReportQuery,
    ) -> Result<PageResponse<CatalogReportResponse>, ReportError> {
        Ok(PageResponse::new(Vec::new(), 0, 20, 0))
    }

    async fn find_all_for_excel(&self, query: &CatalogPdfQuery) -> Result<Vec<CatalogReportResponse>, ReportError> {
        *self.query.lock().expect("lock") = Some(query.clone());
        Ok(self.items.clone())
    }
}

struct FakeExcel {
    rows: Arc<Mutex<Vec<CatalogExcelRow>>>,
}

impl CatalogExcelPort for FakeExcel {
    fn generate_excel(&self, items: &[CatalogExcelRow]) -> Vec<u8> {
        *self.rows.lock().expect("lock") = items.to_vec();
        b"PK-test".to_vec()
    }
}

fn item(product_id: Uuid, name: &str, warehouse: &str, quantity: f64) -> CatalogReportResponse {
    CatalogReportResponse {
        product_id,
        product_name: name.into(),
        sku: format!("SKU-{name}"),
        category_id: Uuid::new_v4(),
        category_name: "Cat".into(),
        composite: false,
        warehouse_id: Uuid::new_v4(),
        warehouse_name: warehouse.into(),
        quantity,
        base_unit: "UNIT".into(),
        active: true,
    }
}

#[tokio::test]
async fn aggregates_stock_per_product_and_sorts_by_name() {
    let product_a = Uuid::new_v4();
    let product_b = Uuid::new_v4();
    let query = Arc::new(Mutex::new(None));
    let rows = Arc::new(Mutex::new(Vec::new()));
    let use_case = GenerateCatalogExcelUseCase::new(
        FakeRepository {
            items: vec![
                item(product_b, "beta", "WH1", 2.0),
                item(product_a, "Alpha", "WH1", 4.0),
                item(product_a, "Alpha", "WH2", 3.5),
            ],
            query: query.clone(),
        },
        FakeExcel { rows: rows.clone() },
    );

    let bytes = use_case
        .execute(CatalogPdfQuery {
            search: Some("x".into()),
            category_id: None,
            warehouse_id: None,
            composite: None,
            with_stock: Some(true),
            low_stock: None,
        })
        .await
        .expect("excel");
    assert_eq!(bytes, b"PK-test");

    let captured = rows.lock().expect("lock");
    assert_eq!(captured.len(), 2);
    assert_eq!(captured[0].product_name, "Alpha");
    assert_eq!(captured[0].total_stock, 7.5);
    assert_eq!(captured[1].product_name, "beta");
    assert_eq!(captured[1].total_stock, 2.0);
    let saved_query = query.lock().expect("lock").clone().expect("query");
    assert_eq!(saved_query.with_stock, Some(true));
}
