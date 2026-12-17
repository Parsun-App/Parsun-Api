use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;

pub async fn execute<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    id: Uuid,
) -> Result<UserResponse, UserError> {
    access_service::require_permission(actor_id, "USERS", "VIEW_DETAIL").await?;
    let user = repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| UserError::NotFound(format!("User not found with ID: {id}")))?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(user_mapper::to_response(&user, true, language))
}

pub async fn execute_self<R: UserRepository>(
    repository: &R,
    user_id: Uuid,
) -> Result<UserResponse, UserError> {
    let user = repository
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| UserError::NotFound(format!("User not found with ID: {user_id}")))?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(user_id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(user_mapper::to_response(&user, true, language))
}
