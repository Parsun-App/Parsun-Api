use uuid::Uuid;

use crate::features::partners::customers::profile::domain::entity::customer::CustomerError;
use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;

pub struct DeleteCustomerUseCase<R: CustomerRepository> {
    repository: R,
}

impl<R: CustomerRepository> DeleteCustomerUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), CustomerError> {
        if !self.repository.exists_by_id(id).await? {
            return Err(CustomerError::NotFound(format!(
                "Customer not found with id: {id}"
            )));
        }
        if self.repository.has_associated_records(id).await? {
            return Err(CustomerError::HasAssociatedRecords(id.to_string()));
        }
        self.repository.delete(id).await
    }
}
