use crate::features::portal::application::dto::request::PortalLoginRequest;
use crate::features::portal::application::dto::response::PortalAuthResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;
use crate::features::portal::application::domain::repository::*;
use crate::shared::infrastructure::security::{auth_settings, issue_access_token};

pub struct PortalLoginUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> PortalLoginUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, request: PortalLoginRequest) -> Result<PortalAuthResponse, PortalError> {
        let rif = request
            .rif
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("RIF is required".into()))?
            .to_owned();
        let password = request
            .password
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Password is required".into()))?;

        let customer = self
            .repository
            .find_customer_auth_by_rif(&rif)
            .await?
            .ok_or_else(|| PortalError::Unauthorized("Invalid RIF or password".into()))?;

        let can_authenticate = customer.active
            && customer.portal_access
            && customer
                .portal_password
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty());
        if !can_authenticate {
            return Err(PortalError::Unauthorized(
                "Account is not active or portal access is disabled".into(),
            ));
        }

        let hash = customer.portal_password.clone().unwrap_or_default();
        if !laravel::hash::check(&password, &hash).await {
            return Err(PortalError::Unauthorized("Invalid RIF or password".into()));
        }

        let (access_token, expires_in) = issue_access_token(
            customer.id,
            customer.email.as_deref().unwrap_or(""),
            "PORTAL_CUSTOMER",
        )?;
        let refresh_token = laravel::str::uuid().to_string();
        let expires_secs = (auth_settings().refresh_token_expiration / 1000) as i32;
        self.repository
            .save_refresh_token(customer.id, &refresh_token, expires_secs)
            .await?;

        Ok(PortalAuthResponse {
            access_token,
            refresh_token,
            expires_in,
            customer: CustomerResponseMapper::to_summary(&customer),
        })
    }
}
