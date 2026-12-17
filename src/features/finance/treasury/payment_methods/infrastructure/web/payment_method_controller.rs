use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::payment_methods::application::create::request::create_payment_method_request::CreatePaymentMethodRequest;
use crate::features::finance::treasury::payment_methods::application::create::use_case::create_payment_method_use_case::CreatePaymentMethodUseCase;
use crate::features::finance::treasury::payment_methods::application::delete::use_case::delete_payment_method_use_case::DeletePaymentMethodUseCase;
use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::application::queries::use_case::get_payment_method_by_id_use_case::GetPaymentMethodByIdUseCase;
use crate::features::finance::treasury::payment_methods::application::queries::use_case::list_payment_methods_use_case::{ListPaymentMethodsQuery, ListPaymentMethodsUseCase};
use crate::features::finance::treasury::payment_methods::application::toggle::use_case::toggle_payment_method_use_case::TogglePaymentMethodUseCase;
use crate::features::finance::treasury::payment_methods::application::update::request::update_payment_method_request::UpdatePaymentMethodRequest;
use crate::features::finance::treasury::payment_methods::application::update::use_case::update_payment_method_use_case::UpdatePaymentMethodUseCase;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(_user): Authenticated<JwtUser>,
    Json(request): Json<CreatePaymentMethodRequest>,
) -> laravel::Result<Created<PaymentMethodResponse>> {
    let response = CreatePaymentMethodUseCase::new()
        .execute(request)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListPaymentMethodsQuery>,
) -> laravel::Result<Json<PageResponse<PaymentMethodResponse>>> {
    let response = ListPaymentMethodsUseCase::new()
        .execute(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_by_id(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PaymentMethodResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetPaymentMethodByIdUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn update(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdatePaymentMethodRequest>,
) -> laravel::Result<Json<PaymentMethodResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let current_active: Option<bool> = laravel::db::query!("SELECT is_active FROM payment_methods WHERE id = {id}")
        .scalar::<bool>()
        .await?;
    if let Some(current_active) = current_active {
        crate::features::platform::auth::authorization::application::services::access_service::require_active_toggle_if_changed(
            user.id,
            current_active,
            request.is_active,
        )
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    }
    let response = UpdatePaymentMethodUseCase::new()
        .execute(id, request)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn toggle(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PaymentMethodResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    crate::features::platform::auth::authorization::application::services::access_service::require_active_toggle(user.id)
        .await
        .map_err(|error| crate::shared::infrastructure::i18n::http_error(error.status(), error))?;
    let response = TogglePaymentMethodUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id: Uuid = parse_uuid(&id).map_err(FinanceError::into_http)?;
    DeletePaymentMethodUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(NoContent)
}
