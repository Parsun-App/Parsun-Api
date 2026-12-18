use uuid::Uuid;

use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::inventory::warehouses::stock::application::dto::response::warehouse_stock_response::WarehouseStockResponse;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;
use crate::shared::dto::PageResponse;

pub struct GetWarehouseStockUseCase<W: WarehouseRepository, S: WarehouseStockRepository> {
    warehouses: W,
    stocks: S,
}

impl<W: WarehouseRepository, S: WarehouseStockRepository> GetWarehouseStockUseCase<W, S> {
    pub fn new(warehouses: W, stocks: S) -> Self {
        Self { warehouses, stocks }
    }

    pub async fn execute(
        &self,
        warehouse_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<WarehouseStockResponse>, StockError> {
        self.warehouses
            .find_by_id(warehouse_id)
            .await?
            .ok_or(StockError::WarehouseNotFound(warehouse_id))?;
        let page = page.max(0);
        let size = if size <= 0 { 20 } else { size };
        let (entries, total) = self.stocks.find_by_warehouse_id_paged(warehouse_id, page, size).await?;
        let content = entries
            .into_iter()
            .map(|entry| {
                WarehouseStockResponse::from_stock(
                    &entry.stock,
                    entry.product_code,
                    entry.product_name,
                    entry.composite,
                )
            })
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
