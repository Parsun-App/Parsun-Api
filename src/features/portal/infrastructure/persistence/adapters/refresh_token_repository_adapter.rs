use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::entity::RefreshToken;
use crate::features::portal::application::domain::repository::RefreshTokenRepository;
use crate::features::portal::infrastructure::persistence::repositories::refresh_token_queries;

impl RefreshTokenRepository for PostgresPortalRepository {
    async fn save_refresh_token(&self, subject_id: Uuid, token: &str, expires_secs: i32) -> Result<(), PortalError> {
        refresh_token_queries::save_refresh_token(subject_id, token, expires_secs).await
    }

    async fn find_refresh_token(&self, token: &str) -> Result<Option<RefreshToken>, PortalError> {
        refresh_token_queries::find_refresh_token(token).await
    }

    async fn revoke_refresh_token(&self, token: &str) -> Result<bool, PortalError> {
        refresh_token_queries::revoke_refresh_token(token).await
    }
}
