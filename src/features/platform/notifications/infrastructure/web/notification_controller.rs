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

fn to_http(error: NotificationError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            NotificationError::Validation(format!("Invalid notification id: {raw}")),
        )
    })
}

fn repository() -> NotificationRepositoryAdapter {
    NotificationRepositoryAdapter::new()
}
fn preferences_repository() -> PostgresNotificationPreferencesRepository {
    PostgresNotificationPreferencesRepository::new()
}

pub async fn list(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<NotificationListQuery>,
) -> laravel::Result<Json<Vec<NotificationResponse>>> {
    let content = notification_service::list_responses(&repository(), user.id, query.unread)
        .await
        .map_err(to_http)?;
    Ok(Json(content))
}

pub async fn unread_count(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Json<UnreadCountResponse>> {
    let count = notification_service::count_unread(&repository(), user.id)
        .await
        .map_err(to_http)?;
    Ok(Json(UnreadCountResponse { count }))
}

pub async fn mark_as_read(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<NotificationResponse>> {
    let id = parse_id(id)?;
    let notification = notification_service::mark_as_read_response(&repository(), id, user.id)
        .await
        .map_err(to_http)?;
    Ok(Json(notification))
}

pub async fn mark_all_as_read(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<NoContent> {
    notification_service::mark_all_as_read(&repository(), user.id)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub async fn preferences(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Json<PreferencesResponse>> {
    let response = notification_preferences_service::get_response(&preferences_repository(), user.id)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn update_preferences(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdatePreferencesRequest>,
) -> laravel::Result<Json<PreferencesResponse>> {
    let response = notification_preferences_service::update_from_request(&preferences_repository(), user.id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
