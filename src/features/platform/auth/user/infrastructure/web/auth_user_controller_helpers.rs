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
use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;

pub(crate) fn to_http(error: UserError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn repository() -> PostgresUserRepository {
    PostgresUserRepository::new()
}
