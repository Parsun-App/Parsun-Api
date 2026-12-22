use laravel::auth::Authenticated;
use laravel::http::{Created, Json, Request};
use laravel::prelude::*;

use crate::features::portal::application::dto::request::{
    ListPortalPaymentsQuery, PaymentSummaryQuery, PendingCheckQuery,
};
use crate::features::portal::application::dto::response::{
    PaymentListResponse, PaymentMethodResponse, PaymentResponse, PortalPaymentSummaryResponse,
};
use crate::features::portal::application::operations::use_case::{
    GetPendingPortalPaymentsUseCase, GetPortalPaymentUseCase, ListPortalPaymentMethodsUseCase,
    ListPortalPaymentsUseCase, PayPortalAllDebtUseCase, PayPortalInvoiceUseCase, PayPortalPartialDebtUseCase,
    RegisterPortalPaymentUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, parse_id, repository, to_http};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn list_payments(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListPortalPaymentsQuery>,
) -> laravel::Result<Json<PageResponse<PaymentListResponse>>> {
    let id = customer_id(&user)?;
    let response = ListPortalPaymentsUseCase::new(repository())
        .execute_page(id, query)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_summary(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PaymentSummaryQuery>,
) -> laravel::Result<Json<PortalPaymentSummaryResponse>> {
    let id = customer_id(&user)?;
    let response = ListPortalPaymentsUseCase::new(repository())
        .get_summary(id, query)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_payment(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let payment_id = parse_id(id)?;
    let response = GetPortalPaymentUseCase::new(repository())
        .execute(customer, payment_id)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn pay_invoice(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    request: Request,
) -> laravel::Result<Created<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let invoice_id = parse_id(id)?;
    let response = PayPortalInvoiceUseCase::new(repository())
        .execute_request(customer, invoice_id, &request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn pay_all_debt(
    Authenticated(user): Authenticated<JwtUser>,
    request: Request,
) -> laravel::Result<Created<Vec<PaymentResponse>>> {
    let customer = customer_id(&user)?;
    let response = PayPortalAllDebtUseCase::new(repository())
        .execute_request(customer, &request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn pay_partial_debt(
    Authenticated(user): Authenticated<JwtUser>,
    request: Request,
) -> laravel::Result<Created<Vec<PaymentResponse>>> {
    let customer = customer_id(&user)?;
    let response = PayPortalPartialDebtUseCase::new(repository())
        .execute_request(customer, &request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn pending_check(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PendingCheckQuery>,
) -> laravel::Result<Json<Vec<PaymentListResponse>>> {
    let customer = customer_id(&user)?;
    let response = GetPendingPortalPaymentsUseCase::new(repository())
        .execute(customer, query.invoice_id)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn register_payment(
    Authenticated(user): Authenticated<JwtUser>,
    request: Request,
) -> laravel::Result<Created<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let response = RegisterPortalPaymentUseCase::new(repository())
        .execute_request(customer, &request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn register_advance_payment(
    Authenticated(user): Authenticated<JwtUser>,
    request: Request,
) -> laravel::Result<Created<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let response = RegisterPortalPaymentUseCase::new(repository())
        .execute_advance_request(customer, &request)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_payment_methods(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Vec<PaymentMethodResponse>>> {
    let _ = customer_id(&user)?;
    let response = ListPortalPaymentMethodsUseCase::new(repository())
        .execute()
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}
