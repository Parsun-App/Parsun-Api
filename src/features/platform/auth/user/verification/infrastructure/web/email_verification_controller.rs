use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent, Response};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::features::platform::auth::user::infrastructure::persistence::adapters::postgres_user_repository::PostgresUserRepository;
use crate::features::platform::auth::user::verification::application::exceptions::EmailVerificationError;
use crate::features::platform::auth::user::verification::application::services::email_verification_service;
use crate::features::platform::auth::user::verification::infrastructure::persistence::adapters::postgres_email_verification_store::PostgresEmailVerificationStore;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::input]
#[validate(anyone)]
#[derive(Debug)]
pub struct ConfirmRequest {
    pub token: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmResponse {
    pub email_verified: bool,
}

fn to_http(error: EmailVerificationError) -> laravel::Error {
    crate::shared::infrastructure::i18n::http_error(error.status(), error)
}

pub async fn resend(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Response> {
    let store = PostgresEmailVerificationStore::new();
    let repository = PostgresUserRepository::new();
    email_verification_service::resend(&store, &repository, user.id)
        .await
        .map_err(to_http)?;
    Ok(NoContent
        .with_status(202)
        .with_header("cache-control", "no-store"))
}

pub async fn confirm(
    Json(request): Json<ConfirmRequest>,
) -> laravel::Result<Response> {
    let store = PostgresEmailVerificationStore::new();
    let repository = PostgresUserRepository::new();
    email_verification_service::confirm(&store, &repository, request.token.as_deref())
        .await
        .map_err(to_http)?;
    Ok(Json(ConfirmResponse { email_verified: true })
        .with_header("cache-control", "no-store"))
}
