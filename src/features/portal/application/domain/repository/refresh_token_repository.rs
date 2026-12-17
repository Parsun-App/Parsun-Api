use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::entity::RefreshToken;

#[allow(async_fn_in_trait)]
pub trait RefreshTokenRepository {
    async fn save_refresh_token(&self, subject_id: Uuid, token: &str, expires_secs: i32) -> Result<(), PortalError>;
    async fn find_refresh_token(&self, token: &str) -> Result<Option<RefreshToken>, PortalError>;
    async fn revoke_refresh_token(&self, token: &str) -> Result<bool, PortalError>;
}
