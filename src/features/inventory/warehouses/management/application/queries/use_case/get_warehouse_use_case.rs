use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::dto::response::WarehouseMapper;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_detail_response::WarehouseDetailResponse;
use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;

pub struct GetWarehouseUseCase<R: WarehouseRepository> {
    repository: R,
}

impl<R: WarehouseRepository> GetWarehouseUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<WarehouseDetailResponse, WarehouseError> {
        let warehouse = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(WarehouseError::NotFound(id))?;
        let deletable = !self.repository.has_associated_records(id).await?;
        Ok(WarehouseMapper::to_detail(&warehouse, deletable))
    }
}
