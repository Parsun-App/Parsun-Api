use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;

#[derive(Debug, Clone)]
pub struct WarehouseStockEntry {
    pub stock: WarehouseStock,
    pub product_code: String,
    pub product_name: String,
    pub composite: bool,
}

#[allow(async_fn_in_trait)]
pub trait WarehouseStockRepository {
    async fn save(&self, stock: &WarehouseStock) -> Result<WarehouseStock, StockError>;
    async fn exists_by_warehouse_id_and_product_id(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<bool, StockError>;
    async fn find_by_warehouse_id_and_product_id_for_update(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<WarehouseStock>, StockError>;
    async fn find_or_create_by_warehouse_id_and_product_id_for_update(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<WarehouseStock, StockError>;
    async fn find_by_warehouse_id_paged(
        &self,
        warehouse_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<(Vec<WarehouseStockEntry>, i64), StockError>;
}
