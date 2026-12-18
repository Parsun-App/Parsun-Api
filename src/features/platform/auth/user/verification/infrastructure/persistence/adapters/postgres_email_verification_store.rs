use laravel::db;
use uuid::Uuid;

use crate::features::platform::auth::user::verification::application::ports::out::email_verification_store::EmailVerificationStore;
use crate::features::platform::auth::user::verification::domain::entity::verification_token::VerificationToken;

#[derive(Debug, db::FromRow)]
struct TokenRow {
    id: Uuid,
    user_id: Uuid,
    token_hash: String,
    expired: bool,
    used: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PostgresEmailVerificationStore;

impl PostgresEmailVerificationStore {
    pub fn new() -> Self {
        Self
    }
}

impl EmailVerificationStore for PostgresEmailVerificationStore {
    async fn invalidate_active(&self, user_id: Uuid) -> laravel::Result<()> {
        db::query!(
            "UPDATE email_verification_tokens SET used_at = CURRENT_TIMESTAMP
             WHERE user_id = {user_id} AND used_at IS NULL"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn create(&self, token: &VerificationToken, ttl_seconds: i64) -> laravel::Result<()> {
        let id = token.id;
        let user_id = token.user_id;
        let token_hash = token.token_hash.clone();
        db::query!(
            "INSERT INTO email_verification_tokens (id, user_id, token_hash, expires_at, created_at)
             VALUES ({id}, {user_id}, {token_hash}, CURRENT_TIMESTAMP + ({ttl_seconds} * interval '1 second'), CURRENT_TIMESTAMP)"
        )
        .insert()
        .await?;
        Ok(())
    }

    async fn find_by_hash(&self, token_hash: &str) -> laravel::Result<Option<VerificationToken>> {
        let row: Option<TokenRow> = db::query!(
            "SELECT id, user_id, token_hash,
                    expires_at <= CURRENT_TIMESTAMP AS expired,
                    used_at IS NOT NULL AS used
             FROM email_verification_tokens WHERE token_hash = {token_hash}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| VerificationToken {
            id: row.id,
            user_id: row.user_id,
            token_hash: row.token_hash,
            expired: row.expired,
            used: row.used,
        }))
    }

    async fn mark_used(&self, id: Uuid) -> laravel::Result<bool> {
        let affected = db::query!(
            "UPDATE email_verification_tokens SET used_at = CURRENT_TIMESTAMP
             WHERE id = {id} AND used_at IS NULL"
        )
        .update()
        .await?;
        Ok(affected > 0)
    }

    async fn last_issued_epoch(&self, user_id: Uuid) -> laravel::Result<Option<i64>> {
        db::query!(
            "SELECT CAST(EXTRACT(EPOCH FROM MAX(created_at)) AS bigint) AS last_issued
             FROM email_verification_tokens WHERE user_id = {user_id}"
        )
        .scalar::<i64>()
        .await
    }
}
