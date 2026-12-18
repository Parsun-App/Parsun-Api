use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;

use crate::features::platform::auth::authentication::application::dto::response::{
    AuthenticationResponse, UserResponse,
};
use crate::features::platform::auth::authentication::application::login::request::{
    LoginRequest, RefreshTokenRequest,
};
use crate::features::platform::auth::authentication::application::services::auth_service::{self, AuthError};
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: AuthError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status_code(), &error)
}

pub async fn login(Json(body): Json<LoginRequest>) -> laravel::Result<Json<AuthenticationResponse>> {
    Ok(Json(auth_service::login(body).await.map_err(to_http)?))
}

pub async fn refresh(Json(body): Json<RefreshTokenRequest>) -> laravel::Result<Json<AuthenticationResponse>> {
    Ok(Json(auth_service::refresh(body).await.map_err(to_http)?))
}

pub async fn logout(Json(body): Json<RefreshTokenRequest>) -> laravel::Result<NoContent> {
    auth_service::logout(body).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn profile(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Json<UserResponse>> {
    Ok(Json(auth_service::profile(user.id).await.map_err(to_http)?))
}
