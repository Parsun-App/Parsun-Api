use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use serde::Deserialize;

use crate::features::platform::auth::preferences::application::services::user_preferences_service as service;
use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePreferencesRequest {
    pub theme_mode: Option<String>,
    pub color_mode: Option<String>,
    pub shortcuts_enabled: Option<bool>,
    pub show_shortcut_hints: Option<bool>,
    pub language: Option<String>,
}

fn repository() -> PostgresUserPreferencesRepository { PostgresUserPreferencesRepository::new() }

pub async fn current(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<UserPreferences>> {
    let preferences = service::current(&repository(), user.id).await?;
    Ok(Json(preferences))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdatePreferencesRequest>,
) -> laravel::Result<Json<UserPreferences>> {
    let theme_mode = request.theme_mode.as_deref().ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, "Theme mode is required")
    })?;
    let color_mode = request.color_mode.as_deref().ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, "Color mode is required")
    })?;
    let shortcuts_enabled = request.shortcuts_enabled.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, "Shortcuts enabled is required")
    })?;
    let show_shortcut_hints = request.show_shortcut_hints.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, "Show shortcut hints is required")
    })?;
    if let Some(language) = request.language.as_deref() {
        if !matches!(language, "es" | "en") {
            return Err(crate::shared::infrastructure::i18n::http_error(400, "Unsupported language"));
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
    let updated = service::update(&repository(), user.id, preferences, request.language)
        .await?;
    Ok(Json(updated))
}
