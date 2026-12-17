use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_response::StockOverviewResponse;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_overview_query_gateway::StockOverviewQueryGateway;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;

pub struct GetStockOverviewUseCase<G: StockOverviewQueryGateway> {
    gateway: G,
}

impl<G: StockOverviewQueryGateway> GetStockOverviewUseCase<G> {
    pub fn new(gateway: G) -> Self {
        Self { gateway }
    }

    pub async fn execute(&self, filter: StockOverviewFilter) -> Result<StockOverviewResponse, StockError> {
        self.gateway.search(&filter).await
    }
}
