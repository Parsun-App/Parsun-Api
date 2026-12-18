use uuid::Uuid;

use crate::features::platform::auth::preferences::application::dto::request::update_preferences_request::UpdatePreferencesRequest;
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

pub async fn update_from_request<R: UserPreferencesRepository>(
    repository: &R,
    user_id: Uuid,
    request: UpdatePreferencesRequest,
) -> laravel::Result<UserPreferences> {
    let theme_mode = request
        .theme_mode
        .as_deref()
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, "Theme mode is required"))?;
    let color_mode = request
        .color_mode
        .as_deref()
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, "Color mode is required"))?;
    let shortcuts_enabled = request
        .shortcuts_enabled
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, "Shortcuts enabled is required"))?;
    let show_shortcut_hints = request
        .show_shortcut_hints
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, "Show shortcut hints is required"))?;
    if let Some(language) = request.language.as_deref() {
        if !matches!(language, "es" | "en") {
            return Err(crate::shared::infrastructure::i18n::http_error(
                400,
                "Unsupported language",
            ));
        }
    }
    let preferences = UserPreferences::new(
        theme_mode,
        color_mode,
        shortcuts_enabled,
        show_shortcut_hints,
        request.language.as_deref(),
    )
    .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error))?;
    update(repository, user_id, preferences, request.language).await
}
