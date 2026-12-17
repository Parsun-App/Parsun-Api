use uuid::Uuid;

use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;
use crate::features::partners::customers::warehouse_access::application::dto::response::customer_warehouse_access_response::CustomerWarehouseAccessResponse;
use crate::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use crate::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use crate::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;

pub struct GrantWarehouseAccessUseCase<R: CustomerWarehouseAccessRepository, C: CustomerRepository> {
    repository: R,
    customer_repository: C,
}

impl<R: CustomerWarehouseAccessRepository, C: CustomerRepository> GrantWarehouseAccessUseCase<R, C> {
    pub fn new(repository: R, customer_repository: C) -> Self {
        Self {
            repository,
            customer_repository,
        }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        warehouse_id: Uuid,
        granted_by: Uuid,
    ) -> Result<CustomerWarehouseAccessResponse, WarehouseAccessError> {
        let exists_customer = self
            .customer_repository
            .exists_by_id(customer_id)
            .await
            .map_err(|error| WarehouseAccessError::Infrastructure(error.to_string()))?;
        if !exists_customer {
            return Err(WarehouseAccessError::CustomerNotFound(customer_id.to_string()));
        }
        let warehouse = self
            .repository
            .find_warehouse(warehouse_id)
            .await?
            .ok_or(WarehouseAccessError::WarehouseNotFound(warehouse_id))?;
        if self.repository.exists(customer_id, warehouse_id).await? {
            return Err(WarehouseAccessError::AlreadyExists(customer_id, warehouse_id));
        }
        let access = CustomerWarehouseAccess::create(customer_id, warehouse_id, granted_by);
        let saved = self.repository.save(&access).await?;
        Ok(CustomerWarehouseAccessResponse::from(&saved, warehouse.name))
    }
}
