use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::payments::collection::application::approve::request::approve_payment_request::ApprovePaymentRequest;
use crate::features::finance::treasury::payments::collection::application::approve::use_case::approve_payment_use_case::ApprovePaymentUseCase;
use crate::features::finance::treasury::payments::collection::application::create::request::create_payment_request::CreatePaymentRequest;
use crate::features::finance::treasury::payments::collection::application::create::use_case::create_payment_use_case::CreatePaymentUseCase;
use crate::features::finance::treasury::payments::collection::application::delete::use_case::delete_payment_use_case::DeletePaymentUseCase;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_list_response::PaymentListResponse;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_result_response::PaymentResultResponse;
use crate::features::finance::treasury::payments::collection::application::pay_customer_debt::request::pay_customer_debt_request::PayCustomerDebtRequest;
use crate::features::finance::treasury::payments::collection::application::pay_customer_debt::use_case::pay_all_customer_debt_use_case::PayAllCustomerDebtUseCase;
use crate::features::finance::treasury::payments::collection::application::pay_invoice::request::pay_invoice_request::PayInvoiceRequest;
use crate::features::finance::treasury::payments::collection::application::pay_invoice::use_case::pay_invoice_use_case::PayInvoiceUseCase;
use crate::features::finance::treasury::payments::collection::application::pay_partial_debt::request::pay_partial_debt_request::PayPartialDebtRequest;
use crate::features::finance::treasury::payments::collection::application::pay_partial_debt::use_case::pay_partial_debt_use_case::PayPartialDebtUseCase;
use crate::features::finance::treasury::payments::collection::application::queries::use_case::get_all_payments_use_case::{GetAllPaymentsQuery, GetAllPaymentsUseCase};
use crate::features::finance::treasury::payments::collection::application::queries::use_case::get_payment_by_id_use_case::GetPaymentByIdUseCase;
use crate::features::finance::treasury::payments::collection::application::reject::request::reject_payment_request::RejectPaymentRequest;
use crate::features::finance::treasury::payments::collection::application::reject::use_case::reject_payment_use_case::RejectPaymentUseCase;
use crate::features::finance::treasury::payments::collection::application::update::request::update_payment_request::UpdatePaymentRequest;
use crate::features::finance::treasury::payments::collection::application::update::use_case::update_payment_use_case::UpdatePaymentUseCase;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(request): Valid<CreatePaymentRequest>,
) -> laravel::Result<Created<PaymentResponse>> {
    let response = CreatePaymentUseCase::new()
        .execute(request, user.id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn get_all(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<GetAllPaymentsQuery>,
) -> laravel::Result<Json<PageResponse<PaymentListResponse>>> {
    let response = GetAllPaymentsUseCase::new()
        .execute_page(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_by_id(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PaymentResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetPaymentByIdUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn approve(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<ApprovePaymentRequest>,
) -> laravel::Result<Json<PaymentResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = ApprovePaymentUseCase::new()
        .execute(id, request, user.id, &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn reject(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<RejectPaymentRequest>,
) -> laravel::Result<Json<PaymentResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = RejectPaymentUseCase::new()
        .execute(id, request, user.id, &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn pay_invoice(
    Authenticated(user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Valid(request): Valid<PayInvoiceRequest>,
) -> laravel::Result<Created<PaymentResultResponse>> {
    let invoice_id = parse_uuid(&invoice_id).map_err(FinanceError::into_http)?;
    let response = PayInvoiceUseCase::new()
        .execute(invoice_id, request, user.id, &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn pay_all_customer_debt(
    Authenticated(user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    Valid(request): Valid<PayCustomerDebtRequest>,
) -> laravel::Result<Created<PaymentResultResponse>> {
    let customer_id = parse_uuid(&customer_id).map_err(FinanceError::into_http)?;
    let response = PayAllCustomerDebtUseCase::new()
        .execute(customer_id, request, user.id, &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn pay_partial_debt(
    Authenticated(user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    Valid(request): Valid<PayPartialDebtRequest>,
) -> laravel::Result<Created<PaymentResultResponse>> {
    let customer_id = parse_uuid(&customer_id).map_err(FinanceError::into_http)?;
    let response = PayPartialDebtUseCase::new()
        .execute(customer_id, request, user.id, &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdatePaymentRequest>,
) -> laravel::Result<Json<PaymentResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = UpdatePaymentUseCase::new()
        .execute(id, request)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    DeletePaymentUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(NoContent)
}
