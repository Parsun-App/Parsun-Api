use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;

#[allow(async_fn_in_trait)]
pub trait WarehouseRepository {
    async fn save(&self, warehouse: &Warehouse) -> Result<Warehouse, WarehouseError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, WarehouseError>;
    async fn exists_by_code(&self, code: &str) -> Result<bool, WarehouseError>;
    async fn has_associated_records(&self, id: Uuid) -> Result<bool, WarehouseError>;
    async fn list(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(Warehouse, bool)>, i64), WarehouseError>;
    async fn options(&self, active: Option<bool>) -> Result<Vec<(Uuid, String)>, WarehouseError>;
}
