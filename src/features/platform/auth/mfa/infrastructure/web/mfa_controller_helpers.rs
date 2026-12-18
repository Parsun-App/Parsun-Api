use crate::features::platform::auth::authentication::application::dto::response::authentication_response::AuthenticationResponse;
pub use crate::features::platform::auth::mfa::application::dto::request::mfa_requests::{
    CodeRequest, DisableRequest, PasswordRequest, VerifyRequest,
};
use crate::features::platform::auth::mfa::application::exceptions::MfaError;
use crate::features::platform::auth::mfa::application::services::mfa_service::{
    self, MfaSetup, MfaStatus, RecoveryCodes,
};
use crate::features::platform::auth::mfa::infrastructure::persistence::adapters::postgres_mfa_store::PostgresMfaStore;
use crate::shared::infrastructure::security::JwtUser;
use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent, Response};
use laravel::prelude::*;
use serde::Deserialize;

pub(crate) fn to_http(error: MfaError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub(crate) fn store() -> PostgresMfaStore {
    PostgresMfaStore::new()
}
