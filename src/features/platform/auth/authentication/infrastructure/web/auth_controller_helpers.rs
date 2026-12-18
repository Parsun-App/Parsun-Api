use crate::features::platform::auth::authentication::application::dto::response::{
    AuthenticationResponse, UserResponse,
};
use crate::features::platform::auth::authentication::application::login::request::{LoginRequest, RefreshTokenRequest};
use crate::features::platform::auth::authentication::application::services::auth_service::{self, AuthError};
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;

pub(crate) fn to_http(error: AuthError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status_code(), &error)
}
