use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;

pub async fn execute<R: UserRepository>(repository: &R, actor_id: Uuid, id: Uuid) -> Result<(), UserError> {
    access_service::lock_administration().await?;
    access_service::require_permission(actor_id, "USERS", "DELETE").await?;
    access_service::protect_administrator(actor_id, id, None, false).await?;
    repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| UserError::NotFound(format!("User not found with id: {id}")))?;
    if repository.has_associated_records(id).await? {
        return Err(UserError::Conflict(format!(
            "User {id} has associated records and cannot be deleted"
        )));
    }
    repository.delete(id).await?;
    Ok(())
}
