use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::services::user_photo_service;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::input]
#[validate(anyone)]
pub struct PhotoUpload {
    pub file: Option<UploadedFile>,
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, UserError::Validation(format!("Invalid user id: {raw}")))
    })
}

fn photo_response(bytes: Vec<u8>) -> Response {
    Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff")
}

async fn upload_bytes(mut form: PhotoUpload) -> laravel::Result<Vec<u8>> {
    let file = form
        .file
        .take()
        .ok_or_else(|| crate::shared::infrastructure::i18n::http_error(400, UserError::Validation("Upload a PNG or JPEG image".into())))?;
    file.bytes()
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error.to_string()))
}

pub async fn own_photo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Response> {
    Ok(photo_response(user_photo_service::read_photo(user.id).await?))
}

pub async fn upload_own_photo(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<UserResponse>> {
    let bytes = upload_bytes(form).await?;
    user_photo_service::upload_photo(user.id, bytes).await.map(Json)
}

pub async fn delete_own_photo(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<UserResponse>> {
    user_photo_service::remove_photo(user.id).await.map(Json)
}

pub async fn user_photo(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Response> {
    let id = parse_id(id)?;
    Ok(photo_response(user_photo_service::read_photo(id).await?))
}

pub async fn upload_user_photo(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    let bytes = upload_bytes(form).await?;
    user_photo_service::upload_photo(id, bytes).await.map(Json)
}

pub async fn delete_user_photo(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<UserResponse>> {
    let id = parse_id(id)?;
    user_photo_service::remove_photo(id).await.map(Json)
}
