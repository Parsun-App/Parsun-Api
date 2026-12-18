use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::ports::r#in::warehouse_directory_entry::WarehouseDirectoryEntry;

#[allow(async_fn_in_trait)]
pub trait WarehouseDirectoryQuery {
    async fn find_by_id(
        &self,
        warehouse_id: Uuid,
    ) -> Result<
        Option<WarehouseDirectoryEntry>,
        crate::features::inventory::warehouses::management::application::exceptions::WarehouseError,
    >;
}
