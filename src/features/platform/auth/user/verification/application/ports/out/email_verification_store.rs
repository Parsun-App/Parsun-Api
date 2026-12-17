use uuid::Uuid;

use crate::features::platform::auth::user::verification::domain::entity::verification_token::VerificationToken;

#[allow(async_fn_in_trait)]
pub trait EmailVerificationStore {
    async fn invalidate_active(&self, user_id: Uuid) -> laravel::Result<()>;
    async fn create(&self, token: &VerificationToken, ttl_seconds: i64) -> laravel::Result<()>;
    async fn find_by_hash(&self, token_hash: &str) -> laravel::Result<Option<VerificationToken>>;
    async fn mark_used(&self, id: Uuid) -> laravel::Result<bool>;
    async fn last_issued_epoch(&self, user_id: Uuid) -> laravel::Result<Option<i64>>;
}
