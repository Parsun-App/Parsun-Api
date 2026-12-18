use uuid::Uuid;

use crate::features::inventory::warehouses::management::application::dto::response::WarehouseMapper;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_detail_response::WarehouseDetailResponse;
use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::application::update::request::update_warehouse_request::UpdateWarehouseRequest;
use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct UpdateWarehouseUseCase<R: WarehouseRepository> {
    repository: R,
}

impl<R: WarehouseRepository> UpdateWarehouseUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateWarehouseRequest,
    ) -> Result<WarehouseDetailResponse, WarehouseError> {
        self.execute_with_actor(id, request, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: Uuid,
        request: UpdateWarehouseRequest,
        actor_id: Option<Uuid>,
    ) -> Result<WarehouseDetailResponse, WarehouseError> {
        let mut warehouse = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(WarehouseError::NotFound(id))?;
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle_if_changed(actor_id, warehouse.is_active(), request.active)
                .await
                .map_err(|error| WarehouseError::Forbidden(error.to_string()))?;
        }
        warehouse.update(
            request.name.as_deref().unwrap_or_default(),
            request.address,
            request.postal_code,
            request.active,
        )?;
        let saved = self.repository.save(&warehouse).await?;
        Ok(WarehouseMapper::to_detail(&saved, true))
    }
}
