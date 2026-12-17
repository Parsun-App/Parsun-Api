use crate::features::platform::auth::authentication::application::dto::response::{
    AuthenticatedEntityResponse, AuthenticationResponse,
};
use crate::features::portal::application::dto::request::RefreshTokenRequest;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::repository::*;
use crate::shared::infrastructure::security::{auth_settings, issue_access_token};

pub struct RefreshTokenUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> RefreshTokenUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, request: RefreshTokenRequest) -> Result<AuthenticationResponse, PortalError> {
        let token = request
            .refresh_token
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| PortalError::Unauthorized("Invalid refresh token".into()))?;
        let stored = self
            .repository
            .find_refresh_token(&token)
            .await?
            .ok_or_else(|| PortalError::Unauthorized("Invalid refresh token".into()))?;
        if !stored.valid {
            return Err(PortalError::Unauthorized(
                "Refresh token is expired or revoked".into(),
            ));
        }
        if stored.subject_type != "CUSTOMER" {
            return Err(PortalError::Unauthorized("Invalid refresh token".into()));
        }
        let customer = self
            .repository
            .find_customer_auth_by_id(stored.subject_id)
            .await?
            .ok_or_else(|| PortalError::Unauthorized("Customer not found".into()))?;
        let can_authenticate = customer.active
            && customer.portal_access
            && customer
                .portal_password
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty());
        if !can_authenticate {
            return Err(PortalError::Unauthorized("Account is not active".into()));
        }

        self.repository.revoke_refresh_token(&token).await?;
        let new_refresh_token = laravel::str::uuid().to_string();
        let expires_secs = (auth_settings().refresh_token_expiration / 1000) as i32;
        self.repository
            .save_refresh_token(customer.id, &new_refresh_token, expires_secs)
            .await?;

        let (access_token, expires_in) = issue_access_token(
            customer.id,
            customer.email.as_deref().unwrap_or(""),
            "PORTAL_CUSTOMER",
        )?;

        Ok(AuthenticationResponse {
            access_token,
            refresh_token: new_refresh_token,
            token_type: "Bearer".into(),
            expires_in,
            entity: Some(AuthenticatedEntityResponse {
                id: customer.id,
                email: customer.email.unwrap_or_default(),
                user_name: customer.legal_name,
                kind: "CUSTOMER".into(),
                role: "PORTAL_CUSTOMER".into(),
                active: customer.active,
                created_at: customer.created_at,
                updated_at: customer.updated_at,
                photo_path: None,
            }),
            mfa_required: false,
            challenge_token: None,
        })
    }
}
