pub use crate::features::platform::auth::user::application::dto::request::user_photo_request::PhotoUpload;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::services::user_photo_service;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, UserError::Validation(format!("Invalid user id: {raw}")))
    })
}

pub(crate) fn photo_response(bytes: Vec<u8>) -> Response {
    Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header("cache-control", "no-store")
        .with_header("x-content-type-options", "nosniff")
}

pub(crate) async fn upload_bytes(mut form: PhotoUpload) -> laravel::Result<Vec<u8>> {
    let file = form.file.take().ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, UserError::Validation("Upload a PNG or JPEG image".into()))
    })?;
    file.bytes()
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(400, error.to_string()))
}
