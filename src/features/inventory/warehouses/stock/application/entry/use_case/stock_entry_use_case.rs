use std::collections::HashMap;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::stock::application::entry::request::stock_entry_request::StockEntryRequest;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::{
    CatalogProduct, StockCatalogGateway,
};
use crate::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use crate::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

pub struct StockEntryUseCase<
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
    StockEntryUseCase<W, S, M, C>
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
        request: StockEntryRequest,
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

        let mut cache: HashMap<Uuid, CatalogProduct> = HashMap::new();
        let mut responses = Vec::new();

        for (product_id, quantity, notes) in items {
            let product = load_product(&self.catalog, &mut cache, product_id).await?;
            if product.composite {
                let components = product.components.clone();
                for component in components {
                    let required = component.quantity.clone() * quantity.clone();
                    let mut stock = self
                        .stocks
                        .find_by_warehouse_id_and_product_id_for_update(warehouse_id, component.product_id)
                        .await?
                        .ok_or_else(|| StockError::InsufficientStock {
                            product_id: component.product_id,
                            warehouse_id,
                            available: Decimal::from(0_i64),
                            requested: required.clone(),
                        })?;
                    let available = stock.quantity();
                    if available < required {
                        return Err(StockError::InsufficientStock {
                            product_id: component.product_id,
                            warehouse_id,
                            available,
                            requested: required,
                        });
                    }
                    let previous = stock.quantity();
                    stock.remove_stock(required.clone())?;
                    let saved_stock = self.stocks.save(&stock).await?;
                    let component_product = load_product(&self.catalog, &mut cache, component.product_id).await?;
                    let movement = StockMovement::create_with_reference(
                        warehouse_id,
                        component.product_id,
                        MovementType::ComponentExit,
                        required,
                        previous,
                        saved_stock.quantity(),
                        None,
                        None,
                        Some(ReferenceType::Manual),
                        None,
                        None,
                        Some(format!("Component consumed for: {}", product.name)),
                    );
                    let saved_movement = self.movements.save(&movement).await?;
                    responses.push(StockMovementResponse::from_movement(
                        &saved_movement,
                        None,
                        component_product.code.clone(),
                        component_product.name.clone(),
                        None,
                    ));
                }
            }

            let mut stock = self
                .stocks
                .find_or_create_by_warehouse_id_and_product_id_for_update(warehouse_id, product.id)
                .await?;
            let previous = stock.quantity();
            stock.add_stock(quantity.clone())?;
            let saved_stock = self.stocks.save(&stock).await?;
            let movement = StockMovement::create_with_reference(
                warehouse_id,
                product.id,
                MovementType::Entry,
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

pub fn parse_uuid(raw: Option<String>, missing: &str, field: &str) -> Result<Uuid, StockError> {
    let value = raw.ok_or_else(|| StockError::Validation(missing.to_owned()))?;
    Uuid::parse_str(&value).map_err(|_| StockError::Validation(format!("Invalid {field} id: {value}")))
}

async fn load_product<C: StockCatalogGateway>(
    catalog: &C,
    cache: &mut HashMap<Uuid, CatalogProduct>,
    product_id: Uuid,
) -> Result<CatalogProduct, StockError> {
    if let Some(product) = cache.get(&product_id) {
        return Ok(product.clone());
    }
    let product = catalog.get_product(product_id).await?;
    cache.insert(product.id, product.clone());
    Ok(product)
}
