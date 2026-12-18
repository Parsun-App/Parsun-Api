use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::stock::application::entry::use_case::stock_entry_use_case::parse_uuid;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::exit::request::stock_exit_request::StockExitRequest;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::StockCatalogGateway;
use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

pub struct StockExitUseCase<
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
    StockExitUseCase<W, S, M, C>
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
        request: StockExitRequest,
    ) -> Result<Vec<StockMovementResponse>, StockError> {
        let warehouse = self
            .warehouses
            .find_by_id(warehouse_id)
            .await?
            .ok_or(StockError::WarehouseNotFound(warehouse_id))?;
        if !warehouse.is_active() {
            return Err(StockError::WarehouseNotActive(warehouse_id));
        }

        let raw_items = request.items.unwrap_or_default();
        if raw_items.is_empty() {
            return Err(StockError::Validation("At least one item is required".into()));
        }
        let mut items = Vec::new();
        for raw in raw_items {
            let product_id = parse_uuid(raw.product_id, "Product ID is required", "product")?;
            let quantity = raw
                .quantity
                .ok_or_else(|| StockError::Validation("Quantity is required".into()))?;
            if quantity <= Decimal::from(0_i64) {
                return Err(StockError::Validation("Quantity must be at least 0.0001".into()));
            }
            if raw.notes.as_ref().is_some_and(|notes| notes.chars().count() > 500) {
                return Err(StockError::Validation("Notes cannot exceed 500 characters".into()));
            }
            items.push((product_id, quantity, raw.notes));
        }

        for (product_id, quantity, _) in &items {
            let product = self.catalog.get_product(*product_id).await?;
            let stock = self
                .stocks
                .find_by_warehouse_id_and_product_id_for_update(warehouse_id, product.id)
                .await?
                .ok_or(StockError::ProductNotInWarehouse {
                    product_id: product.id,
                    warehouse_id,
                })?;
            let available = stock.quantity();
            if available < quantity.clone() {
                return Err(StockError::InsufficientStock {
                    product_id: product.id,
                    warehouse_id,
                    available,
                    requested: quantity.clone(),
                });
            }
        }

        let mut responses = Vec::new();
        for (product_id, quantity, notes) in items {
            let product = self.catalog.get_product(product_id).await?;
            let mut stock = self
                .stocks
                .find_by_warehouse_id_and_product_id_for_update(warehouse_id, product.id)
                .await?
                .ok_or(StockError::ProductNotInWarehouse {
                    product_id: product.id,
                    warehouse_id,
                })?;
            let previous = stock.quantity();
            stock.remove_stock(quantity.clone())?;
            let saved_stock = self.stocks.save(&stock).await?;
            let movement = StockMovement::create_with_reference(
                warehouse_id,
                product.id,
                MovementType::Exit,
                quantity,
                previous,
                saved_stock.quantity(),
                None,
                None,
                Some(ReferenceType::Manual),
                None,
                None,
                notes,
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
