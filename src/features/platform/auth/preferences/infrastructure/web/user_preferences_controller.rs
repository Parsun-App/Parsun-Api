use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::platform::auth::preferences::application::dto::request::update_preferences_request::UpdatePreferencesRequest;
use crate::features::platform::auth::preferences::application::services::user_preferences_service as service;
use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::shared::infrastructure::security::JwtUser;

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
    let updated = service::update_from_request(&repository(), user.id, request).await?;
    Ok(Json(updated))
}
