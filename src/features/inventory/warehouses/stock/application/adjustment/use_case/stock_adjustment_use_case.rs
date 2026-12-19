use std::collections::HashSet;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::stock::application::adjustment::request::stock_adjustment_request::StockAdjustmentRequest;
use crate::features::inventory::warehouses::stock::application::entry::use_case::stock_entry_use_case::parse_uuid;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::StockCatalogGateway;
use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

pub struct StockAdjustmentUseCase<
    W: WarehouseRepository,
    S: WarehouseStockRepository,
    M: StockMovementRepository,
    C: StockCatalogGateway,
> {
    warehouses: W,
    stocks: S,
    movements: M,
    catalog: C,
}

impl<W: WarehouseRepository, S: WarehouseStockRepository, M: StockMovementRepository, C: StockCatalogGateway>
    StockAdjustmentUseCase<W, S, M, C>
{
    pub fn new(warehouses: W, stocks: S, movements: M, catalog: C) -> Self {
        Self {
            warehouses,
            stocks,
            movements,
            catalog,
        }
    }

    pub async fn execute(
        &self,
        warehouse_id: Uuid,
        request: StockAdjustmentRequest,
    ) -> Result<Vec<StockMovementResponse>, StockError> {
        let warehouse = self
            .warehouses
            .find_by_id(warehouse_id)
            .await?
            .ok_or(StockError::WarehouseNotFound(warehouse_id))?;
        if !warehouse.is_active() {
            return Err(StockError::WarehouseNotActive(warehouse_id));
        }
        let notes = request.notes;
        if notes.as_ref().is_some_and(|notes| notes.chars().count() > 500) {
            return Err(StockError::Validation("Notes cannot exceed 500 characters".into()));
        }
        let raw_items = request.items.unwrap_or_default();
        if raw_items.is_empty() {
            return Err(StockError::Validation("At least one item is required".into()));
        }

        let zero = Decimal::from(0_i64);
        let mut items = Vec::new();
        let mut seen = HashSet::new();
        for raw in raw_items {
            let product_id = parse_uuid(raw.product_id, "Product ID is required", "product")?;
            if !seen.insert(product_id) {
                return Err(StockError::Validation("Duplicate product in adjustment".into()));
            }
            let adjustment = raw
                .adjustment
                .ok_or_else(|| StockError::Validation("Adjustment is required".into()))?;
            if adjustment == zero {
                return Err(StockError::Validation("Adjustment cannot be zero".into()));
            }
            items.push((product_id, adjustment));
        }

        let mut responses = Vec::with_capacity(items.len());
        for (product_id, adjustment) in items {
            let product = self.catalog.get_product(product_id).await?;
            let mut stock = self
                .stocks
                .find_or_create_by_warehouse_id_and_product_id_for_update(warehouse_id, product.id)
                .await?;
            let previous = stock.quantity();
            let new_quantity = previous.clone() + adjustment.clone();
            if new_quantity < zero {
                return Err(StockError::Validation(
                    "Adjusted quantity cannot be negative".into(),
                ));
            }
            stock.adjust_stock(new_quantity)?;
            let saved_stock = self.stocks.save(&stock).await?;
            let movement = StockMovement::create(
                warehouse_id,
                product.id,
                MovementType::Adjustment,
                adjustment.abs(),
                previous,
                saved_stock.quantity(),
                None,
                None,
                notes.clone(),
            );
            let saved_movement = self.movements.save(&movement).await?;
            responses.push(StockMovementResponse::from_movement(
                &saved_movement,
                None,
                product.code.clone(),
                product.name.clone(),
                None,
            ));
        }
        Ok(responses)
    }
}
