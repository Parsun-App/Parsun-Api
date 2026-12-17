use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[allow(async_fn_in_trait)]
pub trait StockMovementRepository {
    async fn save(&self, movement: &StockMovement) -> Result<StockMovement, StockError>;
    async fn find_paged(
        &self,
        warehouse_id: Uuid,
        product_id: Option<Uuid>,
        movement_type: Option<MovementType>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<StockMovement>, i64), StockError>;
}
