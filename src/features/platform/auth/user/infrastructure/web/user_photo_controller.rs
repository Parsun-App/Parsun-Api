use laravel::auth::Authenticated;
use laravel::http::{Json, Response, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

use super::user_photo_controller_helpers::*;
pub use crate::features::platform::auth::user::application::dto::request::user_photo_request::PhotoUpload;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::services::user_photo_service;
use crate::shared::infrastructure::security::JwtUser;

pub async fn own_photo(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Response> {
    Ok(photo_response(user_photo_service::read_photo(user.id).await?))
}

pub async fn upload_own_photo(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(form): Valid<PhotoUpload>,
) -> laravel::Result<Json<UserResponse>> {
    let bytes = upload_bytes(form).await?;
    user_photo_service::upload_photo(user.id, bytes).await.map(Json)
}

pub async fn delete_own_photo(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Json<UserResponse>> {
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
