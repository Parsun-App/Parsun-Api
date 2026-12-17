use crate::features::inventory::warehouses::management::application::create::request::create_warehouse_request::CreateWarehouseRequest;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_detail_response::WarehouseDetailResponse;
use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::application::dto::response::WarehouseMapper;
use crate::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;

pub struct CreateWarehouseUseCase<R: WarehouseRepository> {
    repository: R,
}

impl<R: WarehouseRepository> CreateWarehouseUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, request: CreateWarehouseRequest) -> Result<WarehouseDetailResponse, WarehouseError> {
        let code = request.code.unwrap_or_default().trim().to_uppercase();
        if self.repository.exists_by_code(&code).await? {
            return Err(WarehouseError::DuplicateCode(code));
        }
        let warehouse = Warehouse::create(
            &code,
            request.name.as_deref().unwrap_or_default(),
            request.address,
            request.state,
            request.municipality,
            request.postal_code,
        )?;
        let saved = self.repository.save(&warehouse).await?;
        Ok(WarehouseMapper::to_detail(&saved, true))
    }
}
