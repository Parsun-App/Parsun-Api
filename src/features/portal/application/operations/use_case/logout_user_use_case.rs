use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::request::LogoutRequest;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub struct LogoutUserUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> LogoutUserUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, request: LogoutRequest) -> Result<(), PortalError> {
        let token = request
            .refresh_token
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| PortalError::Validation("Refresh token is required".into()))?;
        let revoked = self.repository.revoke_refresh_token(&token).await?;
        if !revoked {
            return Err(PortalError::Unauthorized("Invalid refresh token".into()));
        }
        Ok(())
    }
}
