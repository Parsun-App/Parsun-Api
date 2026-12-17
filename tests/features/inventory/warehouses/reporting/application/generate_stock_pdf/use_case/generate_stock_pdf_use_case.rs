use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::{StockGroupBy, StockPdfQuery};
use app::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use app::features::inventory::warehouses::reporting::application::generate_stock_pdf::use_case::generate_stock_pdf_use_case::GenerateStockPdfUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::stock_pdf_port::StockPdfPort;
use app::features::inventory::warehouses::reporting::application::ports::out::stock_report_repository_port::StockReportRepositoryPort;

#[derive(Clone)]
struct FakeRepository {
    items: Vec<StockReportResponse>,
    fail: bool,
    query: Arc<Mutex<Option<StockPdfQuery>>>,
}

impl StockReportRepositoryPort for FakeRepository {
    async fn find_all_for_pdf(&self, query: &StockPdfQuery) -> Result<Vec<StockReportResponse>, ReportError> {
        *self.query.lock().expect("lock") = Some(query.clone());
        if self.fail {
            return Err(ReportError::Infrastructure("repo failed".into()));
        }
        Ok(self.items.clone())
    }
}

struct FakePdf {
    received: Arc<Mutex<Vec<StockReportResponse>>>,
}

impl StockPdfPort for FakePdf {
    fn generate_pdf(&self, items: &[StockReportResponse], _group_by: StockGroupBy) -> Vec<u8> {
        self.received.lock().expect("lock").extend_from_slice(items);
        b"%PDF-stock".to_vec()
    }
}

#[tokio::test]
async fn delegates_to_repository_and_pdf_port() {
    let query = Arc::new(Mutex::new(None));
    let received = Arc::new(Mutex::new(Vec::new()));
    let use_case = GenerateStockPdfUseCase::new(
        FakeRepository {
            items: vec![StockReportResponse {
                warehouse_name: "WH".into(),
                product_name: "Rice".into(),
                sku: "R-1".into(),
                category_name: "Cat".into(),
                quantity: 5.0,
                purchase_price: 2.0,
                base_unit: "UNIT".into(),
                status: "IN_STOCK".into(),
            }],
            fail: false,
            query: query.clone(),
        },
        FakePdf {
            received: received.clone(),
        },
    );
    let bytes = use_case
        .execute(StockPdfQuery {
            warehouse_ids: Vec::new(),
            category_ids: Vec::new(),
            with_stock: Some(true),
            low_stock: None,
            group_by: StockGroupBy::Warehouse,
        })
        .await
        .expect("pdf");
    assert_eq!(bytes, b"%PDF-stock");
    assert_eq!(received.lock().expect("lock").len(), 1);
    assert_eq!(
        query.lock().expect("lock").as_ref().expect("query").with_stock,
        Some(true)
    );

    let use_case = GenerateStockPdfUseCase::new(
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
        .execute(StockPdfQuery {
            warehouse_ids: Vec::new(),
            category_ids: Vec::new(),
            with_stock: None,
            low_stock: None,
            group_by: StockGroupBy::Warehouse,
        })
        .await
        .expect_err("error");
    assert!(matches!(error, ReportError::Infrastructure(_)));
}
