use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;
use crate::features::platform::auth::preferences::application::dto::request::update_preferences_request::UpdatePreferencesRequest;
use crate::features::platform::auth::preferences::application::services::user_preferences_service as service;
use crate::features::platform::auth::preferences::domain::entity::user_preferences::UserPreferences;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn repository() -> PostgresUserPreferencesRepository {
    PostgresUserPreferencesRepository::new()
}
