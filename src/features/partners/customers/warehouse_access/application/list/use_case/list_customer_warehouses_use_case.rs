use uuid::Uuid;

use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;
use crate::features::partners::customers::warehouse_access::application::dto::response::customer_warehouse_access_response::CustomerWarehouseAccessResponse;
use crate::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use crate::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;

pub struct ListCustomerWarehousesUseCase<R: CustomerWarehouseAccessRepository, C: CustomerRepository> {
    repository: R,
    customer_repository: C,
}

impl<R: CustomerWarehouseAccessRepository, C: CustomerRepository> ListCustomerWarehousesUseCase<R, C> {
    pub fn new(repository: R, customer_repository: C) -> Self {
        Self {
            repository,
            customer_repository,
        }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
    ) -> Result<Vec<CustomerWarehouseAccessResponse>, WarehouseAccessError> {
        let exists_customer = self
            .customer_repository
            .exists_by_id(customer_id)
            .await
            .map_err(|error| WarehouseAccessError::Infrastructure(error.to_string()))?;
        if !exists_customer {
            return Err(WarehouseAccessError::CustomerNotFound(customer_id.to_string()));
        }
        let accesses = self.repository.find_by_customer(customer_id).await?;
        let mut responses = Vec::with_capacity(accesses.len());
        for access in accesses {
            let name = self
                .repository
                .find_warehouse(access.warehouse_id)
                .await?
                .map(|warehouse| warehouse.name)
                .unwrap_or_else(|| "Unknown".to_owned());
            responses.push(CustomerWarehouseAccessResponse::from(&access, name));
        }
        Ok(responses)
    }
}
