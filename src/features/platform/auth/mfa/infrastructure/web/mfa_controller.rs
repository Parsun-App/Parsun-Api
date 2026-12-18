use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent, Response};
use laravel::prelude::*;
use serde::Deserialize;

use crate::features::platform::auth::authentication::application::dto::response::authentication_response::AuthenticationResponse;
use crate::features::platform::auth::mfa::application::exceptions::MfaError;
use crate::features::platform::auth::mfa::application::services::mfa_service::{
    self, MfaSetup, MfaStatus, RecoveryCodes,
};
use crate::features::platform::auth::mfa::infrastructure::persistence::adapters::postgres_mfa_store::PostgresMfaStore;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct PasswordRequest {
    pub password: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct CodeRequest {
    pub code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct DisableRequest {
    pub password: Option<String>,
    pub code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
#[serde(rename_all = "camelCase")]
pub struct VerifyRequest {
    pub challenge_token: Option<String>,
    pub code: Option<String>,
}

fn to_http(error: MfaError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

fn store() -> PostgresMfaStore {
    PostgresMfaStore::new()
}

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
