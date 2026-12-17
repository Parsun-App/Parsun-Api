use laravel::db;
use uuid::Uuid;

use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::domain::entity::RefreshToken;
use crate::features::portal::infrastructure::persistence::entities::RefreshTokenRow;

pub async fn save_refresh_token(subject_id: Uuid, token: &str, expires_secs: i32) -> Result<(), PortalError> {
    let id = Uuid::new_v4();
    db::query!(
        "INSERT INTO refresh_tokens (id, subject_id, subject_type, token, expires_at, revoked, created_at)
         VALUES ({id}, {subject_id}, 'CUSTOMER', {token},
                 CURRENT_TIMESTAMP + make_interval(secs => {expires_secs}), false, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn find_refresh_token(token: &str) -> Result<Option<RefreshToken>, PortalError> {
    let row: Option<RefreshTokenRow> = db::query!(
        "SELECT subject_id, subject_type, (revoked = false AND expires_at > CURRENT_TIMESTAMP) AS valid
         FROM refresh_tokens
         WHERE token = {token}
         ORDER BY created_at DESC
         LIMIT 1"
    )
    .select_one_as()
    .await?;
    Ok(row.map(|row| RefreshToken {
        subject_id: row.subject_id,
        subject_type: row.subject_type,
        valid: row.valid,
    }))
}

pub async fn revoke_refresh_token(token: &str) -> Result<bool, PortalError> {
    let existing: Option<Uuid> = db::query!(
        "SELECT id FROM refresh_tokens WHERE token = {token} LIMIT 1"
    )
    .scalar::<Uuid>()
    .await?;
    if existing.is_none() {
        return Ok(false);
    }
    db::query!("UPDATE refresh_tokens SET revoked = true WHERE token = {token}")
        .update()
        .await?;
    Ok(true)
}
