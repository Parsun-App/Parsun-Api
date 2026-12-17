use uuid::Uuid;

use crate::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use crate::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;

pub struct RevokeWarehouseAccessUseCase<R: CustomerWarehouseAccessRepository> {
    repository: R,
}

impl<R: CustomerWarehouseAccessRepository> RevokeWarehouseAccessUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, warehouse_id: Uuid) -> Result<(), WarehouseAccessError> {
        let access = self
            .repository
            .find_by_customer_and_warehouse(customer_id, warehouse_id)
            .await?
            .ok_or(WarehouseAccessError::NotFound(customer_id, warehouse_id))?;
        self.repository.delete(&access).await
    }
}
