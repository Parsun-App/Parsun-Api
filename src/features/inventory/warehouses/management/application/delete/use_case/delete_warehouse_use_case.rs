use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;

pub struct DeleteWarehouseUseCase<R: WarehouseRepository> {
    repository: R,
}

impl<R: WarehouseRepository> DeleteWarehouseUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), WarehouseError> {
        let mut warehouse = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(WarehouseError::NotFound(id))?;
        if self.repository.has_associated_records(id).await? {
            return Err(WarehouseError::HasAssociatedRecords(id));
        }
        warehouse.deactivate();
        self.repository.save(&warehouse).await?;
        Ok(())
    }
}
