use uuid::Uuid;

use crate::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::inventory::warehouses::management::application::ports::r#in::warehouse_directory_entry::WarehouseDirectoryEntry;
use crate::inventory::warehouses::management::application::ports::r#in::warehouse_directory_query::WarehouseDirectoryQuery;
use crate::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;

pub struct RepositoryWarehouseDirectoryQuery<R: WarehouseRepository> {
    warehouses: R,
}

impl<R: WarehouseRepository> RepositoryWarehouseDirectoryQuery<R> {
    pub fn new(warehouses: R) -> Self {
        Self { warehouses }
    }
}

impl<R: WarehouseRepository> WarehouseDirectoryQuery for RepositoryWarehouseDirectoryQuery<R> {
    async fn find_by_id(&self, warehouse_id: Uuid) -> Result<Option<WarehouseDirectoryEntry>, WarehouseError> {
        Ok(self.warehouses.find_by_id(warehouse_id).await?.map(|warehouse| WarehouseDirectoryEntry {
            id: warehouse.id(),
            name: warehouse.name().to_owned(),
            address: warehouse.address().map(str::to_owned),
        }))
    }
}
