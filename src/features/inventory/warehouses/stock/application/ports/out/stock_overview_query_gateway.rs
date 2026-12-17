use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_response::StockOverviewResponse;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::queries::model::stock_overview_filter::StockOverviewFilter;

#[allow(async_fn_in_trait)]
pub trait StockOverviewQueryGateway {
    async fn search(&self, filter: &StockOverviewFilter) -> Result<StockOverviewResponse, StockError>;
}
