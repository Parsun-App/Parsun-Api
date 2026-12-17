use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::reporting::application::ReportError;
use app::features::inventory::warehouses::reporting::application::dto::query::model::stock_pdf_query::{StockGroupBy, StockPdfQuery};
use app::features::inventory::warehouses::reporting::application::dto::response::stock_report_response::StockReportResponse;
use app::features::inventory::warehouses::reporting::application::generate_stock_excel::use_case::generate_stock_excel_use_case::GenerateStockExcelUseCase;
use app::features::inventory::warehouses::reporting::application::ports::out::stock_excel_port::StockExcelPort;
use app::features::inventory::warehouses::reporting::application::ports::out::stock_report_repository_port::StockReportRepositoryPort;

#[derive(Clone)]
struct FakeRepository {
    items: Vec<StockReportResponse>,
}

impl StockReportRepositoryPort for FakeRepository {
    async fn find_all_for_pdf(&self, _query: &StockPdfQuery) -> Result<Vec<StockReportResponse>, ReportError> {
        Ok(self.items.clone())
    }
}

struct FakeExcel {
    received: Arc<Mutex<Vec<StockReportResponse>>>,
}

impl StockExcelPort for FakeExcel {
    fn generate_excel(&self, items: &[StockReportResponse], _group_by: StockGroupBy) -> Vec<u8> {
        self.received.lock().expect("lock").extend_from_slice(items);
        b"PK-stock".to_vec()
    }
}

#[tokio::test]
async fn delegates_to_repository_and_excel_port() {
    let received = Arc::new(Mutex::new(Vec::new()));
    let use_case = GenerateStockExcelUseCase::new(
        FakeRepository {
            items: vec![StockReportResponse {
                warehouse_name: "WH".into(),
                product_name: "Rice".into(),
                sku: "R-1".into(),
                category_name: "Cat".into(),
                quantity: 0.0,
                purchase_price: 2.0,
                base_unit: "UNIT".into(),
                status: "OUT_OF_STOCK".into(),
            }],
        },
        FakeExcel {
            received: received.clone(),
        },
    );
    let bytes = use_case
        .execute(StockPdfQuery {
            warehouse_ids: Vec::new(),
            category_ids: Vec::new(),
            with_stock: Some(false),
            low_stock: None,
            group_by: StockGroupBy::Product,
        })
        .await
        .expect("excel");
    assert_eq!(bytes, b"PK-stock");
    let items = received.lock().expect("lock");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].status, "OUT_OF_STOCK");
}
