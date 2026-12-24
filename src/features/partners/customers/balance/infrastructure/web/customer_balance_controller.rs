use laravel::auth::Authenticated;
use laravel::http::{Created, Json, Request, UploadedFile};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::partners::customers::balance::application::advance::request::create_advance_request::{CreateAdvanceRequest, CreateAdvanceUpload};
use crate::features::partners::customers::balance::application::advance::use_case::create_customer_advance_use_case::CreateCustomerAdvanceUseCase;
use crate::features::partners::customers::balance::application::dto::response::balance_transaction_response::BalanceTransactionResponse;
use crate::features::partners::customers::balance::application::dto::response::customer_balance_response::CustomerBalanceResponse;
use crate::features::partners::customers::balance::application::get::use_case::get_customer_balance_use_case::GetCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::manual::request::create_manual_balance_request::CreateManualBalanceRequest;
use crate::features::partners::customers::balance::application::manual::use_case::create_manual_balance_use_case::CreateManualBalanceUseCase;
use crate::features::partners::customers::balance::application::refund::request::create_refund_request::CreateRefundRequest;
use crate::features::partners::customers::balance::application::refund::use_case::refund_customer_balance_use_case::RefundCustomerBalanceUseCase;
use crate::features::partners::customers::balance::application::services::balance_input;
use crate::features::partners::customers::balance::domain::entity::customer_balance::BalanceError;
use crate::features::partners::customers::balance::infrastructure::persistence::adapters::customer_balance_repository_adapter::CustomerBalanceRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;
pub use crate::features::partners::customers::balance::application::dto::query::customer_balance_query::{GetTransactionsQuery};
use super::customer_balance_controller_helpers::*;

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
    let kinds: Vec<String> = query
        .kind
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect();
    let response = use_case
        .get_transactions_filtered(customer_id, query.page.unwrap_or(0), query.size.unwrap_or(10), &kinds)
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn create_advance(
    Authenticated(user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    request: Request,
) -> laravel::Result<Created<CustomerBalanceResponse>> {
    let customer_id = parse_uuid(customer_id)?;
    let (payload, voucher_paths) = parse_advance_request(&request).await?;
    let amount = balance_input::validate_amount(payload.amount.clone()).map_err(to_http)?;
    let use_case = CreateCustomerAdvanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = if payload.payment_splits.as_ref().is_some_and(|items| !items.is_empty()) {
        let splits = build_advance_splits(&payload, &voucher_paths).await?;
        use_case
            .execute_with_splits(
                customer_id,
                amount,
                splits,
                payload.payment_date.clone(),
                payload.reference_number.clone(),
                voucher_paths.first().cloned(),
                payload.notes.clone(),
                user.id,
            )
            .await
            .map_err(to_http)?
    } else {
        let payment_method_id = balance_input::require_payment_method(payload.payment_method_id).map_err(to_http)?;
        use_case
            .execute(
                customer_id,
                amount,
                Some(payment_method_id),
                payload.notes.clone(),
                user.id,
            )
            .await
            .map_err(to_http)?
    };
    Ok(Created(response))
}

async fn parse_advance_request(request: &Request) -> laravel::Result<(CreateAdvanceRequest, Vec<String>)> {
    if request
        .header("content-type")
        .is_some_and(|value| value.starts_with("multipart/form-data"))
    {
        let upload: CreateAdvanceUpload = request.validate().await?;
        let bytes = upload.request.bytes().await.map_err(|error| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation(format!("Invalid advance request: {error}")),
            )
        })?;
        let payload: CreateAdvanceRequest = serde_json::from_slice(&bytes).map_err(|error| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation(format!("Invalid advance request: {error}")),
            )
        })?;
        let mut paths = Vec::new();
        for file in upload.justificantes.unwrap_or_default() {
            if file.size() == 0 {
                continue;
            }
            let path = file
                .store("payments/justificantes")
                .disk("uploads")
                .await
                .map_err(|error| {
                    crate::shared::infrastructure::i18n::http_error(
                        500,
                        BalanceError::Infrastructure(format!("Error storing voucher: {error}")),
                    )
                })?;
            paths.push(path);
        }
        return Ok((payload, paths));
    }
    let payload: CreateAdvanceRequest = request.validate().await?;
    Ok((payload, Vec::new()))
}

async fn build_advance_splits(
    payload: &CreateAdvanceRequest,
    voucher_paths: &[String],
) -> laravel::Result<
    Vec<crate::features::portal::application::operations::use_case::payment_support::CreatePaymentSplitInput>,
> {
    use crate::features::portal::application::operations::use_case::payment_support::CreatePaymentSplitInput;
    let mut splits = Vec::new();
    for split in payload.payment_splits.clone().unwrap_or_default() {
        let amount = split.amount.ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation("Cada forma de pago debe indicar un monto".into()),
            )
        })?;
        if amount <= laravel::numeric::Decimal::from(0i64) {
            return Err(crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation("El monto de cada forma de pago debe ser mayor a cero".into()),
            ));
        }
        let method_id = split.payment_method_id.ok_or_else(|| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation("Selecciona un método de pago en cada forma de pago".into()),
            )
        })?;
        let active: Option<i64> =
            laravel::db::query!("SELECT COUNT(*) FROM payment_methods WHERE id = {method_id} AND is_active = true")
                .scalar::<i64>()
                .await?;
        if active.unwrap_or(0) == 0 {
            return Err(crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation("Método de pago no válido o inactivo".into()),
            ));
        }
        let reference = split
            .reference_number
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let voucher_path = match split.voucher_index {
            Some(index) if index >= 0 => voucher_paths.get(index as usize).cloned(),
            Some(_) => None,
            None => None,
        };
        if reference.is_none() && voucher_path.is_none() {
            return Err(crate::shared::infrastructure::i18n::http_error(
                400,
                BalanceError::Validation("Cada forma de pago debe tener su referencia o comprobante adjunto".into()),
            ));
        }
        splits.push(CreatePaymentSplitInput {
            payment_method_id: Some(method_id),
            source: "PAYMENT_METHOD".into(),
            amount,
            reference_number: reference,
            voucher_path,
        });
    }
    Ok(splits)
}

pub async fn create_manual_balance(
    Authenticated(user): Authenticated<JwtUser>,
    Params(customer_id): Params<String>,
    Json(request): Json<CreateManualBalanceRequest>,
) -> laravel::Result<Created<CustomerBalanceResponse>> {
    let customer_id = parse_uuid(customer_id)?;
    let amount = balance_input::validate_amount(request.amount).map_err(to_http)?;
    let use_case = CreateManualBalanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = use_case
        .execute(customer_id, amount, request.notes, request.reference, user.id)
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
    let amount = balance_input::validate_amount(request.amount).map_err(to_http)?;
    let payment_method_id = balance_input::require_payment_method(request.payment_method_id).map_err(to_http)?;
    let use_case = RefundCustomerBalanceUseCase::new(CustomerBalanceRepositoryAdapter::new());
    let response = use_case
        .execute(customer_id, amount, Some(payment_method_id), request.notes, user.id)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}
