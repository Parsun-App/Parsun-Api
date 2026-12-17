use uuid::Uuid;

use crate::features::partners::customers::profile::application::dto::response::customer_detail_response::CustomerDetailResponse;
use crate::features::partners::customers::profile::application::mappers::customer_mapper::CustomerMapper;
use crate::features::partners::customers::profile::domain::entity::customer::CustomerError;
use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;

pub struct GetCustomerUseCase<R: CustomerRepository> {
    repository: R,
}

impl<R: CustomerRepository> GetCustomerUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<CustomerDetailResponse, CustomerError> {
        let customer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| CustomerError::NotFound(format!("Customer not found with id: {id}")))?;
        let deletable = !self.repository.has_associated_records(id).await?;
        Ok(CustomerMapper::to_detail(&customer, deletable))
    }
}
