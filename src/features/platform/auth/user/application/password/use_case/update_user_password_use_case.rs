use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::application::password::request::update_user_password_request::UpdateUserPasswordRequest;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::domain::valueobjects::password as password_vo;

pub async fn execute<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    id: Uuid,
    request: UpdateUserPasswordRequest,
) -> Result<UserResponse, UserError> {
    access_service::authorize_account_mutation(actor_id, id, false).await?;
    change(repository, id, request).await
}

pub async fn execute_self<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    request: UpdateUserPasswordRequest,
) -> Result<UserResponse, UserError> {
    access_service::authorize_account_mutation(actor_id, actor_id, true).await?;
    if request
        .current_password
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        return Err(UserError::InvalidCredentials("Current password is required".into()));
    }
    change(repository, actor_id, request).await
}

async fn change<R: UserRepository>(
    repository: &R,
    id: Uuid,
    request: UpdateUserPasswordRequest,
) -> Result<UserResponse, UserError> {
    let mut user = repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| UserError::NotFound(format!("User not found with id: {id}")))?;
    if let Some(current_password) = request
        .current_password
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        if !laravel::hash::check(current_password, &user.password_hash).await {
            return Err(UserError::InvalidCredentials("Current password is incorrect".into()));
        }
    }
    password_vo::validate_raw_password(request.password.as_deref()).map_err(UserError::Validation)?;
    let raw = request.password.unwrap_or_default();
    user.password_hash = laravel::hash::make(&raw).await?.as_str().to_owned();
    let saved = repository.save(&user, false).await?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(saved.id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(user_mapper::to_response(&saved, true, language))
}
