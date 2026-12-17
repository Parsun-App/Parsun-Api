use uuid::Uuid;

use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;

pub async fn current<R: UserPreferencesRepository>(repository: &R, user_id: Uuid) -> laravel::Result<UserPreferences> {
    Ok(repository
        .find_by_user_id(user_id)
        .await?
        .unwrap_or_else(UserPreferences::defaults))
}

pub async fn update<R: UserPreferencesRepository>(
    repository: &R,
    user_id: Uuid,
    preferences: UserPreferences,
    language: Option<String>,
) -> laravel::Result<UserPreferences> {
    let effective = match language {
        Some(language) => language,
        None => current(repository, user_id).await?.language,
    };
    let updated = preferences
        .with_language(&effective)
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error))?;
    repository.save(user_id, &updated).await?;
    Ok(updated)
}
