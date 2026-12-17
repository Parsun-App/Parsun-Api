use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::domain::valueobjects::supported_language;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::application::register::request::register_user_request::profile_of;
use crate::features::platform::auth::user::application::update::request::update_own_profile_request::UpdateOwnProfileRequest;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::domain::valueobjects::user_name;

pub async fn execute<R: UserRepository>(
    repository: &R,
    actor_id: Uuid,
    request: UpdateOwnProfileRequest,
) -> Result<UserResponse, UserError> {
    if let Some(language) = request.language.as_deref() {
        supported_language::require(Some(language)).map_err(UserError::Validation)?;
    }
    let user_name_value = user_name::parse(request.user_name.as_deref()).map_err(UserError::Validation)?;
    let profile = profile_of(
        request.first_name.as_deref(),
        request.last_name.as_deref(),
        request.address.as_ref(),
        request.phone.as_deref(),
    )
    .map_err(UserError::Validation)?;
    access_service::lock_administration().await?;
    let mut user = repository
        .find_by_id(actor_id)
        .await?
        .ok_or_else(|| UserError::NotFound("User not found".into()))?;
    user.user_name = user_name_value;
    user.first_name = profile.first_name;
    user.last_name = profile.last_name;
    user.address = profile.address;
    user.phone = profile.phone;
    let saved = repository.save(&user, false).await?;
    let preferences = PostgresUserPreferencesRepository::new();
    if let Some(language) = request.language {
        let current = preferences
            .find_by_user_id(saved.id)
            .await?
            .unwrap_or_else(UserPreferences::defaults);
        let updated = current.with_language(&language).map_err(UserError::Validation)?;
        preferences.save(saved.id, &updated).await?;
    }
    let language = preferences
        .find_by_user_id(saved.id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(user_mapper::to_response(&saved, true, language))
}
