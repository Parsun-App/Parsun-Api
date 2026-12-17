use uuid::Uuid;

use crate::features::portal::application::dto::request::ChangeCustomerPasswordRequest;
use crate::features::portal::application::dto::response::CustomerSummaryResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;

pub struct ChangeCustomerPasswordUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> ChangeCustomerPasswordUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: ChangeCustomerPasswordRequest,
    ) -> Result<CustomerSummaryResponse, PortalError> {
        let current_password = request
            .current_password
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Current password is required".into()))?;
        let new_password = request
            .new_password
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("New password is required".into()))?;

        let customer = self
            .repository
            .find_customer_auth_by_id(customer_id)
            .await?
            .ok_or_else(|| PortalError::Unauthorized("Customer not found".into()))?;

        let hash = customer.portal_password.clone().unwrap_or_default();
        if !laravel::hash::check(&current_password, &hash).await {
            return Err(PortalError::Unauthorized("Current password is incorrect".into()));
        }

        if new_password != customer.rif {
            PortalAuthorizationService::validate_raw_password(&new_password)?;
        }

        let encoded = laravel::hash::make(&new_password).await?.into_string();
        self.repository
            .update_customer_password(customer_id, &encoded)
            .await?;

        Ok(CustomerSummaryResponse {
            id: customer_id,
            legal_name: customer.legal_name,
            rif: customer.rif,
            alias: None,
            price_type_id: None,
            payment_type: None,
        })
    }
}
