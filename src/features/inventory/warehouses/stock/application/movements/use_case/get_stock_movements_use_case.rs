use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::movements::model::stock_movement_filter::StockMovementFilter;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::application::movements::response::stock_movements_response::StockMovementsResponse;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::StockCatalogGateway;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_movement_query_gateway::StockMovementQueryGateway;
use crate::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::shared::dto::PageResponse;

pub struct GetStockMovementsUseCase<
    W: WarehouseRepository,
    M: StockMovementRepository,
    C: StockCatalogGateway,
    G: StockMovementQueryGateway,
> {
    warehouses: W,
    movements: M,
    catalog: C,
    query_gateway: G,
}

impl<W: WarehouseRepository, M: StockMovementRepository, C: StockCatalogGateway, G: StockMovementQueryGateway>
    GetStockMovementsUseCase<W, M, C, G>
{
    pub fn new(warehouses: W, movements: M, catalog: C, query_gateway: G) -> Self {
        Self {
            warehouses,
            movements,
            catalog,
            query_gateway,
        }
    }

    pub async fn execute(
        &self,
        warehouse_id: Uuid,
        product_id: Option<Uuid>,
        movement_type: Option<MovementType>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<StockMovementResponse>, StockError> {
        let warehouse = self
            .warehouses
            .find_by_id(warehouse_id)
            .await?
            .ok_or(StockError::WarehouseNotFound(warehouse_id))?;
        let page = page.max(0);
        let size = if size <= 0 { 20 } else { size };
        let (movements, total) = self
            .movements
            .find_paged(warehouse_id, product_id, movement_type, page, size)
            .await?;
        let mut content = Vec::with_capacity(movements.len());
        for movement in movements {
            let product = self.catalog.find_product(movement.product_id()).await?;
            let code = product
                .as_ref()
                .map(|p| p.code.clone())
                .unwrap_or_else(|| "UNKNOWN".to_owned());
            let name = product
                .as_ref()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "Unknown".to_owned());
            content.push(StockMovementResponse::from_movement(
                &movement,
                Some(warehouse.name().to_owned()),
                code,
                name,
                None,
            ));
        }
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn execute_filter(&self, filter: StockMovementFilter) -> Result<StockMovementsResponse, StockError> {
        if let Some(warehouse_id) = filter.warehouse_id {
            self.warehouses
                .find_by_id(warehouse_id)
                .await?
                .ok_or(StockError::WarehouseNotFound(warehouse_id))?;
        }
        self.query_gateway.search(&filter).await
    }
}
