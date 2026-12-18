use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent, Response};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use crate::features::platform::auth::user::verification::application::exceptions::EmailVerificationError;
use crate::features::platform::auth::user::verification::application::services::email_verification_service;
use crate::features::platform::auth::user::verification::infrastructure::persistence::adapters::postgres_email_verification_store::PostgresEmailVerificationStore;
use crate::shared::infrastructure::security::JwtUser;
pub use crate::features::platform::auth::user::verification::application::dto::request::email_verification_request::ConfirmRequest;
pub use crate::features::platform::auth::user::verification::application::dto::response::confirm_response::ConfirmResponse;

pub(crate) fn to_http(error: EmailVerificationError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}
