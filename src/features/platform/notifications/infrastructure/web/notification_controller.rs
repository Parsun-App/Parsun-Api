use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;
use serde::Serialize;
use uuid::Uuid;

use crate::features::platform::notifications::application::exceptions::NotificationError;
use crate::features::platform::notifications::application::services::notification_preferences_service;
use crate::features::platform::notifications::application::services::notification_service;
use crate::features::platform::notifications::domain::entity::notification::Notification;
use crate::features::platform::notifications::infrastructure::persistence::adapters::postgres_notification_preferences_repository::PostgresNotificationPreferencesRepository;
use crate::features::platform::notifications::infrastructure::persistence::adapters::notification_repository_adapter::NotificationRepositoryAdapter;
use crate::shared::infrastructure::i18n::notification::translate_notification;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
pub struct NotificationListQuery {
    pub unread: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationResponse {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub message: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    #[serde(rename = "isRead")]
    pub is_read: bool,
    pub created_at: String,
    pub read_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UnreadCountResponse {
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModulePreferenceResponse {
    pub module: String,
    pub label_key: String,
    pub enabled: bool,
}

#[derive(Debug, Serialize)]
pub struct PreferencesResponse {
    pub enabled: bool,
    pub modules: Vec<ModulePreferenceResponse>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct ModulePreferenceRequest {
    pub module: Option<String>,
    #[serde(default)]
    pub enabled: bool,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct UpdatePreferencesRequest {
    #[serde(default)]
    pub enabled: bool,
    pub modules: Option<Vec<ModulePreferenceRequest>>,
}

fn to_http(error: NotificationError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, NotificationError::Validation(format!("Invalid notification id: {raw}")))
    })
}

fn notification_response(notification: Notification) -> NotificationResponse {
    let (title, message) = translate_notification(
        &notification.title,
        &notification.message,
        notification.title_key.as_deref(),
        notification.message_key.as_deref(),
        &notification.message_arguments,
    );
    NotificationResponse {
        id: notification.id,
        kind: notification.kind,
        title,
        message,
        reference_type: notification.reference_type,
        reference_id: notification.reference_id,
        is_read: notification.is_read,
        created_at: notification.created_at,
        read_at: notification.read_at,
    }
}

fn repository() -> NotificationRepositoryAdapter { NotificationRepositoryAdapter::new() }
fn preferences_repository() -> PostgresNotificationPreferencesRepository { PostgresNotificationPreferencesRepository::new() }

pub async fn list(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<NotificationListQuery>,
) -> laravel::Result<Json<Vec<NotificationResponse>>> {
    let notifications = notification_service::list_by_user(&repository(), user.id)
        .await
        .map_err(to_http)?;
    let content = notifications
        .into_iter()
        .filter(|notification| query.unread.is_none_or(|unread| notification.is_read != unread))
        .map(notification_response)
        .collect();
    Ok(Json(content))
}

pub async fn unread_count(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<UnreadCountResponse>> {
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
    let notification = notification_service::mark_as_read(&repository(), id, user.id)
        .await
        .map_err(to_http)?;
    Ok(Json(notification_response(notification)))
}

pub async fn mark_all_as_read(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<NoContent> {
    notification_service::mark_all_as_read(&repository(), user.id)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub async fn preferences(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<PreferencesResponse>> {
    let view = notification_preferences_service::get(&preferences_repository(), user.id)
        .await
        .map_err(to_http)?;
    Ok(Json(PreferencesResponse {
        enabled: view.enabled,
        modules: view
            .modules
            .into_iter()
            .map(|module| ModulePreferenceResponse {
                module: module.module,
                label_key: module.label_key,
                enabled: module.enabled,
            })
            .collect(),
    }))
}

pub async fn update_preferences(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdatePreferencesRequest>,
) -> laravel::Result<Json<PreferencesResponse>> {
    let mut modules = Vec::new();
    if let Some(requested) = request.modules {
        for item in requested {
            let module = item
                .module
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    crate::shared::infrastructure::i18n::http_error(400, NotificationError::Validation("Module is required".into()))
                })?;
            modules.push((module, item.enabled));
        }
    }
    let view = notification_preferences_service::update(
        &preferences_repository(),
        user.id,
        request.enabled,
        modules,
    )
    .await
    .map_err(to_http)?;
    Ok(Json(PreferencesResponse {
        enabled: view.enabled,
        modules: view
            .modules
            .into_iter()
            .map(|module| ModulePreferenceResponse {
                module: module.module,
                label_key: module.label_key,
                enabled: module.enabled,
            })
            .collect(),
    }))
}
