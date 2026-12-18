use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::entry::use_case::stock_entry_use_case::parse_uuid;
use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::minimum::request::update_product_minimum_stock_request::UpdateProductMinimumStockRequest;
use crate::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::WarehouseStockRepository;

pub struct UpdateProductMinimumStockUseCase<S: WarehouseStockRepository> {
    stocks: S,
}

impl<S: WarehouseStockRepository> UpdateProductMinimumStockUseCase<S> {
    pub fn new(stocks: S) -> Self {
        Self { stocks }
    }

    pub async fn execute(&self, product_id: Uuid, request: UpdateProductMinimumStockRequest) -> Result<(), StockError> {
        let raw_items = request.items.unwrap_or_default();
        if raw_items.is_empty() {
            return Err(StockError::Validation("At least one warehouse is required".into()));
        }
        for raw in raw_items {
            let warehouse_id = parse_uuid(raw.warehouse_id, "Warehouse ID is required", "warehouse")?;
            let minimum_stock = raw
                .minimum_stock
                .ok_or_else(|| StockError::Validation("Minimum stock is required".into()))?;
            if minimum_stock < Decimal::from(0_i64) {
                return Err(StockError::Validation("Minimum stock cannot be negative".into()));
            }
            let mut stock = self
                .stocks
                .find_or_create_by_warehouse_id_and_product_id_for_update(warehouse_id, product_id)
                .await?;
            stock.set_minimum_stock(minimum_stock)?;
            self.stocks.save(&stock).await?;
        }
        Ok(())
    }
}
