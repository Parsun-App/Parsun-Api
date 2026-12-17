use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::platform::auth::authorization::application::services::access_service;
use crate::features::platform::auth::preferences::domain::repository::user_preferences_repository::UserPreferencesRepository;
use crate::features::platform::auth::preferences::infrastructure::persistence::adapters::postgres_user_preferences_repository::PostgresUserPreferencesRepository;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::mappers::user_mapper;
use crate::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::input]
#[validate(anyone)]
pub struct PhotoUpload {
    pub file: Option<UploadedFile>,
}

fn to_http(error: UserError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn access_http(error: crate::features::platform::auth::authorization::application::exceptions::AccessError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn repository() -> PostgresUserRepository { PostgresUserRepository::new() }

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, UserError::Validation(format!("Invalid user id: {raw}")))
    })
}

fn base_path() -> std::path::PathBuf {
    std::path::PathBuf::from("storage/app/private")
}

async fn read_photo(user_id: Uuid) -> laravel::Result<Response> {
    let repo = repository();
    let user = repo
        .find_by_id(user_id)
        .await?
        .ok_or_else(|| to_http(UserError::NotFound("User not found".into())))?;
    let Some(path) = user.photo_path else {
        return Err(crate::shared::infrastructure::i18n::http_error(404, UserError::NotFound("Photo not found".into())));
    };
    let full_path = base_path().join(&path);
    let bytes = tokio::fs::read(&full_path)
        .await
        .map_err(|_| crate::shared::infrastructure::i18n::http_error(404, UserError::NotFound("Photo not found".into())))?;
    Ok(Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff"))
}

async fn upload_photo(
    target_id: Uuid,
    mut form: PhotoUpload,
) -> laravel::Result<Json<UserResponse>> {
    let file = form
        .file
        .take()
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, UserError::Validation("Upload a PNG or JPEG image".into())))?;
    let bytes = file
        .bytes()
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error.to_string()))?;
    if bytes.is_empty() {
        return Err(crate::shared::infrastructure::i18n::http_error(400, UserError::Validation("Upload a PNG or JPEG image".into())));
    }
    let relative = format!("users/{target_id}.png");
    let full_path = base_path().join(&relative);
    if let Some(parent) = full_path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    tokio::fs::write(&full_path, &bytes)
        .await
        .map_err(|error| laravel::abort_with(500, error.to_string()))?;
    let repo = repository();
    repo.update_photo(target_id, Some(&relative)).await?;
    let user = repo
        .find_by_id(target_id)
        .await?
        .ok_or_else(|| to_http(UserError::NotFound("User not found".into())))?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(target_id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(Json(user_mapper::to_response(&user, true, language)))
}

async fn remove_photo(target_id: Uuid) -> laravel::Result<Json<UserResponse>> {
    let repo = repository();
    let existing = repo
        .find_by_id(target_id)
        .await?
        .ok_or_else(|| to_http(UserError::NotFound("User not found".into())))?;
    if let Some(path) = existing.photo_path {
        let _ = tokio::fs::remove_file(base_path().join(path)).await;
    }
    repo.update_photo(target_id, None).await?;
    let user = repo
        .find_by_id(target_id)
        .await?
        .ok_or_else(|| to_http(UserError::NotFound("User not found".into())))?;
    let language = PostgresUserPreferencesRepository::new()
        .find_by_user_id(target_id)
        .await?
        .map(|preferences| preferences.language)
        .unwrap_or_else(|| "es".into());
    Ok(Json(user_mapper::to_response(&user, true, language)))
}

pub async fn own_photo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Response> {
    read_photo(user.id).await
}

pub async fn upload_own_photo(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<UserResponse>> {
    access_service::lock_administration().await.map_err(access_http)?;
    upload_photo(user.id, form).await
}

pub async fn delete_own_photo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<UserResponse>> {
    access_service::lock_administration().await.map_err(access_http)?;
    remove_photo(user.id).await
}

pub async fn user_photo(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Response> {
    let id = parse_id(id)?;
    access_service::require_permission(user.id, "USERS", "VIEW_DETAIL").await.map_err(access_http)?;
    read_photo(id).await
}

pub async fn upload_user_photo(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    access_service::lock_administration().await.map_err(access_http)?;
    access_service::require_permission(user.id, "USERS", "EDIT").await.map_err(access_http)?;
    upload_photo(id, form).await
}

pub async fn delete_user_photo(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    access_service::lock_administration().await.map_err(access_http)?;
    access_service::require_permission(user.id, "USERS", "EDIT").await.map_err(access_http)?;
    remove_photo(id).await
}
