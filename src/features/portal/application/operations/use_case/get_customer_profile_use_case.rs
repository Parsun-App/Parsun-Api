use uuid::Uuid;

use crate::features::portal::application::dto::response::PortalProfileResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;
use crate::features::portal::application::domain::repository::*;

pub struct GetCustomerProfileUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GetCustomerProfileUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<PortalProfileResponse, PortalError> {
        let profile = self
            .repository
            .find_customer_profile(customer_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Customer not found: {customer_id}")))?;
        Ok(CustomerResponseMapper::to_profile(&profile))
    }
}
