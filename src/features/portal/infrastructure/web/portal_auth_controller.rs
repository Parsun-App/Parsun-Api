use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;

use crate::features::platform::auth::authentication::application::dto::response::AuthenticationResponse;
use crate::features::portal::application::dto::request::{
    ChangeCustomerPasswordRequest, LogoutRequest, PortalLoginRequest, RefreshTokenRequest,
};
use crate::features::portal::application::dto::response::{CustomerSummaryResponse, PortalAuthResponse};
use crate::features::portal::application::operations::use_case::{
    ChangeCustomerPasswordUseCase, LogoutUserUseCase, PortalLoginUseCase, RefreshTokenUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, repository, to_http};
use crate::shared::infrastructure::security::JwtUser;

pub async fn login(Json(request): Json<PortalLoginRequest>) -> laravel::Result<Json<PortalAuthResponse>> {
    let use_case = PortalLoginUseCase::new(repository());
    let response = use_case.execute(request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn refresh(Json(request): Json<RefreshTokenRequest>) -> laravel::Result<Json<AuthenticationResponse>> {
    let use_case = RefreshTokenUseCase::new(repository());
    let response = use_case.execute(request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn change_password(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<ChangeCustomerPasswordRequest>,
) -> laravel::Result<Json<CustomerSummaryResponse>> {
    let id = customer_id(&user)?;
    let use_case = ChangeCustomerPasswordUseCase::new(repository());
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn logout(Json(request): Json<LogoutRequest>) -> laravel::Result<NoContent> {
    let use_case = LogoutUserUseCase::new(repository());
    use_case.execute(request).await.map_err(to_http)?;
    Ok(NoContent)
}
