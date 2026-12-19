use std::collections::{HashMap, HashSet};

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::stock::application::entry::use_case::stock_entry_use_case::parse_uuid;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::StockCatalogGateway;
use crate::features::inventory::warehouses::stock::application::transfer::request::transfer_stock_request::TransferStockRequest;
use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use crate::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

pub struct TransferStockUseCase<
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
    TransferStockUseCase<W, S, M, C>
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
        source_warehouse_id: Uuid,
        request: TransferStockRequest,
    ) -> Result<Vec<StockMovementResponse>, StockError> {
        let source = self
            .warehouses
            .find_by_id(source_warehouse_id)
            .await?
            .ok_or(StockError::WarehouseNotFound(source_warehouse_id))?;
        if !source.is_active() {
            return Err(StockError::WarehouseNotActive(source_warehouse_id));
        }

        let destination_warehouse_id = parse_uuid(
            request.destination_warehouse_id,
            "Destination warehouse ID is required",
            "warehouse",
        )?;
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
                return Err(StockError::Validation("Duplicate product in transfer".into()));
            }
            let quantity = raw
                .quantity
                .ok_or_else(|| StockError::Validation("Quantity is required".into()))?;
            if quantity <= zero {
                return Err(StockError::Validation("Quantity must be at least 0.0001".into()));
            }
            items.push((product_id, quantity));
        }

        let destination = self
            .warehouses
            .find_by_id(destination_warehouse_id)
            .await?
            .ok_or(StockError::WarehouseNotFound(destination_warehouse_id))?;
        if !destination.is_active() {
            return Err(StockError::WarehouseNotActive(destination_warehouse_id));
        }

        let batch_id = Uuid::new_v4().to_string();
        let mut responses = Vec::with_capacity(items.len() * 2);
        for (product_id, quantity) in items {
            let product = self.catalog.get_product(product_id).await?;
            if !self
                .stocks
                .exists_by_warehouse_id_and_product_id(source_warehouse_id, product.id)
                .await?
            {
                return Err(StockError::ProductNotInWarehouse {
                    product_id: product.id,
                    warehouse_id: source_warehouse_id,
                });
            }

            let mut ids = vec![source_warehouse_id, destination_warehouse_id];
            ids.sort();
            ids.dedup();
            let mut locked: HashMap<Uuid, WarehouseStock> = HashMap::new();
            for id in ids {
                let stock = self
                    .stocks
                    .find_or_create_by_warehouse_id_and_product_id_for_update(id, product.id)
                    .await?;
                locked.insert(id, stock);
            }

            let available = locked
                .get(&source_warehouse_id)
                .map(|stock| stock.quantity())
                .ok_or_else(|| StockError::Infrastructure("Source stock not available".into()))?;
            if available < quantity {
                return Err(StockError::InsufficientStock {
                    product_id: product.id,
                    warehouse_id: source_warehouse_id,
                    available,
                    requested: quantity,
                });
            }

            let mut source_stock = locked
                .remove(&source_warehouse_id)
                .ok_or_else(|| StockError::Infrastructure("Source stock not available".into()))?;
            let source_previous = source_stock.quantity();
            source_stock.remove_stock(quantity.clone())?;
            let saved_source = self.stocks.save(&source_stock).await?;
            let out_movement = StockMovement::create_with_reference(
                source_warehouse_id,
                product.id,
                MovementType::TransferOut,
                quantity.clone(),
                source_previous,
                saved_source.quantity(),
                None,
                Some(batch_id.clone()),
                Some(ReferenceType::Transfer),
                None,
                Some(batch_id.clone()),
                notes.clone(),
            );
            let saved_out = self.movements.save(&out_movement).await?;

            if destination_warehouse_id == source_warehouse_id {
                locked.insert(source_warehouse_id, saved_source);
            }
            let mut destination_stock = locked
                .remove(&destination_warehouse_id)
                .ok_or_else(|| StockError::Infrastructure("Destination stock not available".into()))?;
            let destination_previous = destination_stock.quantity();
            destination_stock.add_stock(quantity.clone())?;
            let saved_destination = self.stocks.save(&destination_stock).await?;
            let in_movement = StockMovement::create_with_reference(
                destination_warehouse_id,
                product.id,
                MovementType::TransferIn,
                quantity,
                destination_previous,
                saved_destination.quantity(),
                Some(saved_out.id()),
                Some(batch_id.clone()),
                Some(ReferenceType::Transfer),
                None,
                Some(batch_id.clone()),
                notes.clone(),
            );
            let saved_in = self.movements.save(&in_movement).await?;

            responses.push(StockMovementResponse::from_movement(
                &saved_out,
                None,
                product.code.clone(),
                product.name.clone(),
                None,
            ));
            responses.push(StockMovementResponse::from_movement(
                &saved_in,
                None,
                product.code.clone(),
                product.name.clone(),
                None,
            ));
        }

        Ok(responses)
    }
}
