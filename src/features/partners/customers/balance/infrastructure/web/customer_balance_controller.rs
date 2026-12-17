use laravel::auth::Authenticated;
use laravel::numeric::Decimal;
use laravel::http::{Created, Json};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::advance::request::create_advance_request::CreateAdvanceRequest;
use crate::features::partners::customers::balance::application::advance::use_case::create_customer_advance_use_case::CreateCustomerAdvanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::balance_transaction_response::BalanceTransactionResponse;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::application::get::use_case::get_customer_balance_use_case::GetCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::refund::request::create_refund_request::CreateRefundRequest;
use crate::features::partners::customers::balance::application::refund::use_case::refund_customer_balance_use_case::RefundCustomerBalanceUseCase;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::infrastructure::persistence::adapters::customer_balance_repository_adapter::CustomerBalanceRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetTransactionsQuery {
    pub page: Option<i64>,
    pub size: Option<i64>,
}

fn to_http(error: BalanceError) -> laravel::Error {
    let status = match &error {
        BalanceError::NotFound(_) => 409,
        BalanceError::Validation(_) => 400,
        BalanceError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_uuid(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            BalanceError::Validation(format!("Invalid UUID: {raw}")),
        )
    })
}

fn validate_amount(amount: Option<Decimal>) -> laravel::Result<Decimal> {
    let amount = amount.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(400, BalanceError::Validation("Amount is required".into()))
    })?;
    if amount <= Decimal::from(0i64) {
        return Err(crate::shared::infrastructure::i18n::http_error(
            400,
            BalanceError::Validation("Amount must be greater than zero".into()),
        ));
    }
    Ok(amount)
}

fn require_payment_method(payment_method_id: Option<Uuid>) -> laravel::Result<Uuid> {
    payment_method_id.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            BalanceError::Validation("Payment method is required".into()),
        )
    })
}

pub async fn get_balance(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
) -> laravel::Result<Json<CustomerBalanceResponse>> {
    let customer_id = parse_uuid(customer_id)?;
    let use_case = GetCustomerBalanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = use_case.execute(customer_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_transactions(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    Query(query): Query<GetTransactionsQuery>,
) -> laravel::Result<Json<PageResponse<BalanceTransactionResponse>>> {
    let customer_id = parse_uuid(customer_id)?;
    let use_case = GetCustomerBalanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = use_case
        .get_transactions(customer_id, query.page.unwrap_or(0), query.size.unwrap_or(10))
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn create_advance(
    Authenticated(user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    Json(request): Json<CreateAdvanceRequest>,
) -> laravel::Result<Created<CustomerBalanceResponse>> {
    let customer_id = parse_uuid(customer_id)?;
    let amount = validate_amount(request.amount)?;
    let payment_method_id = require_payment_method(request.payment_method_id)?;
    let use_case = CreateCustomerAdvanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = use_case
        .execute(customer_id, amount, Some(payment_method_id), request.notes, user.id)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn create_refund(
    Authenticated(user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    Json(request): Json<CreateRefundRequest>,
) -> laravel::Result<Created<CustomerBalanceResponse>> {
    let customer_id = parse_uuid(customer_id)?;
    let amount = validate_amount(request.amount)?;
    let payment_method_id = require_payment_method(request.payment_method_id)?;
    let use_case = RefundCustomerBalanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = use_case
        .execute(customer_id, amount, Some(payment_method_id), request.notes, user.id)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}
