use app::features::inventory::warehouses::stock::application::dto::response::stock_overview_response::{
    StockOverviewResponse, StockOverviewSummary,
};
use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::ports::out::stock_overview_query_gateway::StockOverviewQueryGateway;
use app::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;
use app::features::inventory::warehouses::stock::application::queries::model::stock_overview_group_by::StockOverviewGroupBy;
use app::features::inventory::warehouses::stock::application::queries::use_case::get_stock_overview_use_case::GetStockOverviewUseCase;

#[derive(Clone)]
struct FakeOverviewGateway {
    fail: bool,
}

impl StockOverviewQueryGateway for FakeOverviewGateway {
    async fn search(&self, filter: &StockOverviewFilter) -> Result<StockOverviewResponse, StockError> {
        if self.fail {
            return Err(StockError::Infrastructure("overview failed".into()));
        }
        Ok(StockOverviewResponse {
            stock: None,
            summary: StockOverviewSummary {
                product_count: 1,
                warehouse_count: 1,
                total_quantity: 10.0 + filter.page as f64,
                reserved_quantity: 1.0,
                available_quantity: 9.0,
            },
            warehouses: Vec::new(),
            categories: Vec::new(),
            group_by: filter.group_by,
            groups: None,
        })
    }
}

#[tokio::test]
async fn delegates_filter_to_gateway_and_propagates_errors() {
    let use_case = GetStockOverviewUseCase::new(FakeOverviewGateway { fail: false });
    let filter = StockOverviewFilter::new(None, None, None, 2, 5, StockOverviewGroupBy::Product).expect("filter");
    let response = use_case.execute(filter).await.expect("overview");
    assert_eq!(response.group_by, StockOverviewGroupBy::Product);
    assert_eq!(response.summary.total_quantity, 12.0);

    let use_case = GetStockOverviewUseCase::new(FakeOverviewGateway { fail: true });
    let filter = StockOverviewFilter::new(None, None, None, 0, 10, StockOverviewGroupBy::None).expect("filter");
    let error = use_case.execute(filter).await.expect_err("error");
    assert!(matches!(error, StockError::Infrastructure(_)));
}
