use crate::features::platform::auth::user::application::delete::use_case::delete_user_use_case;
pub use crate::features::platform::auth::user::application::dto::query::user_query::ListUsersQuery;
use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::application::email::request::update_user_email_request::UpdateUserEmailRequest;
use crate::features::platform::auth::user::application::email::use_case::update_user_email_use_case;
use crate::features::platform::auth::user::application::exceptions::UserError;
use crate::features::platform::auth::user::application::password::request::update_user_password_request::UpdateUserPasswordRequest;
use crate::features::platform::auth::user::application::password::use_case::update_user_password_use_case;
use crate::features::platform::auth::user::application::queries::use_case::get_all_users_use_case::{
    self, ListUsersInput,
};
use crate::features::platform::auth::user::application::queries::use_case::get_user_by_id_use_case;
use crate::features::platform::auth::user::application::register::request::register_user_request::RegisterUserRequest;
use crate::features::platform::auth::user::application::register::use_case::register_user_use_case;
use crate::features::platform::auth::user::application::update::request::update_user_request::UpdateUserRequest;
use crate::features::platform::auth::user::application::update::use_case::update_user_use_case;
use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: UserError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, UserError::Validation(format!("Invalid user id: {raw}")))
    })
}

pub(crate) fn repository() -> PostgresUserRepository {
    PostgresUserRepository::new()
}
