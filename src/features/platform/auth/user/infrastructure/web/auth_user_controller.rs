use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;

use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::email::request::update_user_email_request::UpdateUserEmailRequest;
use crate::features::platform::auth::user::application::email::use_case::update_user_email_use_case;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::password::request::update_user_password_request::UpdateUserPasswordRequest;
use crate::features::platform::auth::user::application::password::use_case::update_user_password_use_case;
use crate::features::platform::auth::user::application::register::request::register_user_request::RegisterUserRequest;
use crate::features::platform::auth::user::application::register::use_case::register_user_use_case;
use crate::features::platform::auth::user::application::update::request::update_own_profile_request::UpdateOwnProfileRequest;
use crate::features::platform::auth::user::application::update::use_case::update_own_profile_use_case;
use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use crate::shared::infrastructure::security::JwtUser;

fn to_http(error: UserError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn repository() -> PostgresUserRepository {
    PostgresUserRepository::new()
}

pub async fn register(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<RegisterUserRequest>,
) -> laravel::Result<Created<UserResponse>> {
    let response = register_user_use_case::execute(&repository(), user.id, request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn update_profile(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdateOwnProfileRequest>,
) -> laravel::Result<Json<UserResponse>> {
    let response = update_own_profile_use_case::execute(&repository(), user.id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn change_password(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdateUserPasswordRequest>,
) -> laravel::Result<Json<UserResponse>> {
    let response = update_user_password_use_case::execute_self(&repository(), user.id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn change_email(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<UpdateUserEmailRequest>,
) -> laravel::Result<Json<UserResponse>> {
    let response = update_user_email_use_case::execute_self(&repository(), user.id, request)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
