use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent, Response};
use laravel::prelude::*;
use serde::Deserialize;

use super::mfa_controller_helpers::*;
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

pub async fn status(Authenticated(user): Authenticated<JwtUser>) -> laravel::Result<Response> {
    let result = mfa_service::status(&store(), user.id).await.map_err(to_http)?;
    Ok(Json::<MfaStatus>(result).with_header("cache-control", "no-store"))
}

pub async fn setup(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<PasswordRequest>,
) -> laravel::Result<Response> {
    let password =
        mfa_service::validate_input(request.password.as_deref(), 128, "Password is required").map_err(to_http)?;
    let result = mfa_service::setup(&store(), user.id, &password)
        .await
        .map_err(to_http)?;
    Ok(Json::<MfaSetup>(result).with_header("cache-control", "no-store"))
}

pub async fn enable(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CodeRequest>,
) -> laravel::Result<Response> {
    let code = mfa_service::validate_input(request.code.as_deref(), 64, "Code is required").map_err(to_http)?;
    let result = mfa_service::enable(&store(), user.id, &code).await.map_err(to_http)?;
    Ok(Json::<RecoveryCodes>(result).with_header("cache-control", "no-store"))
}

pub async fn disable(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<DisableRequest>,
) -> laravel::Result<NoContent> {
    let password =
        mfa_service::validate_input(request.password.as_deref(), 128, "Password is required").map_err(to_http)?;
    let code = mfa_service::validate_input(request.code.as_deref(), 64, "Code is required").map_err(to_http)?;
    mfa_service::disable(&store(), user.id, &password, &code)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub async fn verify(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<VerifyRequest>,
) -> laravel::Result<Response> {
    let challenge = mfa_service::validate_input(request.challenge_token.as_deref(), 128, "Challenge token is required")
        .map_err(to_http)?;
    let code = mfa_service::validate_input(request.code.as_deref(), 64, "Code is required").map_err(to_http)?;
    let result = mfa_service::verify(&store(), &challenge, &code)
        .await
        .map_err(to_http)?;
    Ok(Json::<AuthenticationResponse>(result).with_header("cache-control", "no-store"))
}
