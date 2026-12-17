use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;

use crate::features::portal::application::dto::request::{
    ListPortalPaymentsQuery, PayPortalDebtRequest, PayPortalInvoiceRequest,
    PayPortalPartialDebtRequest, PaymentSummaryQuery, PendingCheckQuery,
    RegisterPortalPaymentRequest,
};
use crate::features::portal::application::dto::response::{
    PaymentListResponse, PaymentMethodResponse, PaymentResponse, PortalPaymentSummaryResponse,
};
use crate::features::portal::application::mappers::customer_response_mapper::CustomerResponseMapper;
use crate::features::portal::application::operations::use_case::{
    GetPendingPortalPaymentsUseCase, GetPortalPaymentUseCase, ListPortalPaymentsUseCase,
    PayPortalAllDebtUseCase, PayPortalInvoiceUseCase, PayPortalPartialDebtUseCase,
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
    let use_case = ListPortalPaymentsUseCase::new(repository());
    let response = use_case.execute_page(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_summary(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PaymentSummaryQuery>,
) -> laravel::Result<Json<PortalPaymentSummaryResponse>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalPaymentsUseCase::new(repository());
    let response = use_case.get_summary(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_payment(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let payment_id = parse_id(id)?;
    let use_case = GetPortalPaymentUseCase::new(repository());
    let response = use_case.execute(customer, payment_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn pay_invoice(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<PayPortalInvoiceRequest>,
) -> laravel::Result<Created<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let invoice_id = parse_id(id)?;
    let use_case = PayPortalInvoiceUseCase::new(repository());
    let response = use_case.execute(customer, invoice_id, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn pay_all_debt(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<PayPortalDebtRequest>,
) -> laravel::Result<Created<Vec<PaymentResponse>>> {
    let customer = customer_id(&user)?;
    let use_case = PayPortalAllDebtUseCase::new(repository());
    let response = use_case.execute(customer, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn pay_partial_debt(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<PayPortalPartialDebtRequest>,
) -> laravel::Result<Created<Vec<PaymentResponse>>> {
    let customer = customer_id(&user)?;
    let use_case = PayPortalPartialDebtUseCase::new(repository());
    let response = use_case.execute(customer, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn pending_check(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PendingCheckQuery>,
) -> laravel::Result<Json<Vec<PaymentListResponse>>> {
    let customer = customer_id(&user)?;
    let use_case = GetPendingPortalPaymentsUseCase::new(repository());
    let response = use_case.execute(customer, query.invoice_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn register_payment(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<RegisterPortalPaymentRequest>,
) -> laravel::Result<Created<PaymentResponse>> {
    let customer = customer_id(&user)?;
    let use_case = RegisterPortalPaymentUseCase::new(repository());
    let response = use_case.execute(customer, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_payment_methods(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<Vec<PaymentMethodResponse>>> {
    let _ = customer_id(&user)?;
    let repo = repository();
    let methods = {
        use crate::features::portal::application::domain::repository::PaymentRepository;
        repo.list_payment_methods().await.map_err(to_http)?
    };
    let response = methods
        .iter()
        .map(CustomerResponseMapper::to_payment_method)
        .collect();
    Ok(Json(response))
}
