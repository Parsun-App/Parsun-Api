use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;
use crate::features::platform::notifications::application::dto::request::notification_queries::{
    NotificationListQuery, UpdatePreferencesRequest,
};
use crate::features::platform::notifications::application::dto::response::notification_responses::{
    NotificationResponse, PreferencesResponse, UnreadCountResponse,
};
use crate::features::platform::notifications::application::exceptions::NotificationError;
use crate::features::platform::notifications::application::services::{
    notification_preferences_service, notification_service,
};
use crate::features::platform::notifications::infrastructure::persistence::adapters::postgres_notification_preferences_repository::PostgresNotificationPreferencesRepository;
use crate::features::platform::notifications::infrastructure::persistence::adapters::notification_repository_adapter::NotificationRepositoryAdapter;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn to_http(error: NotificationError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            NotificationError::Validation(format!("Invalid notification id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> NotificationRepositoryAdapter {
    NotificationRepositoryAdapter::new()
}

pub(crate) fn preferences_repository() -> PostgresNotificationPreferencesRepository {
    PostgresNotificationPreferencesRepository::new()
}
