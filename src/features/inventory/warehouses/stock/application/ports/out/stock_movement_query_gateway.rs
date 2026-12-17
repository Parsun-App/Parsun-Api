use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_filter::StockMovementFilter;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movements_response::StockMovementsResponse;

#[allow(async_fn_in_trait)]
pub trait StockMovementQueryGateway {
    async fn search(&self, filter: &StockMovementFilter) -> Result<StockMovementsResponse, StockError>;
}
