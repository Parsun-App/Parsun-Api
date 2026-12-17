use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::email::request::update_user_email_request::UpdateUserEmailRequest;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::domain::valueobjects::email;

pub async fn execute<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    id: Uuid,
    request: UpdateUserEmailRequest,
) -> Result<UserResponse, UserError> {
    access_service::authorize_account_mutation(actor_id, id, false).await?;
    change(repository, id, request).await
}

pub async fn execute_self<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    request: UpdateUserEmailRequest,
) -> Result<UserResponse, UserError> {
    access_service::authorize_account_mutation(actor_id, actor_id, true).await?;
    let user = repository
        .find_by_id(actor_id)
        .await?
        .ok_or_else(|| UserError::NotFound(format!("User not found with id: {actor_id}")))?;
    let current_email = request.current_email.as_deref().unwrap_or("").trim();
    if current_email.is_empty() || !user.email.eq_ignore_ascii_case(current_email) {
        return Err(UserError::InvalidCredentials("Current email is incorrect".into()));
    }
    change(repository, actor_id, request).await
}

async fn change<R: UserRepository>(
    repository: &R,
    id: Uuid,
    request: UpdateUserEmailRequest,
) -> Result<UserResponse, UserError> {
    let mut user = repository
        .find_by_id(id)
        .await?
        .ok_or_else(|| UserError::NotFound(format!("User not found with id: {id}")))?;
    let raw_email = request.email.as_deref().unwrap_or("");
    if raw_email.trim().is_empty() {
        return Err(UserError::Validation("Email is required".into()));
    }
    let new_email = email::parse(Some(raw_email)).map_err(UserError::Validation)?;
    if repository.exists_by_email(&new_email).await? && !user.email.eq_ignore_ascii_case(&new_email) {
        return Err(UserError::Conflict(format!("Email already in use: {raw_email}")));
    }
    user.email = new_email;
    user.email_verified = false;
    let saved = repository.save(&user, false).await?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(saved.id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(user_mapper::to_response(&saved, true, language))
}
