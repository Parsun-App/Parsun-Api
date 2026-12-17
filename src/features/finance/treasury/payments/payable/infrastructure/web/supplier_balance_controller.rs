use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::payments::payable::application::balance::use_case::create_supplier_advance_use_case::CreateSupplierAdvanceUseCase;
use crate::features::finance::treasury::payments::payable::application::balance::use_case::get_supplier_balance_use_case::{GetSupplierBalanceUseCase, TransactionsQuery};
use crate::features::finance::treasury::payments::payable::application::balance::use_case::refund_supplier_balance_use_case::RefundSupplierBalanceUseCase;
use crate::features::finance::treasury::payments::payable::application::dto::request::supplier_balance_movement_request::SupplierBalanceMovementRequest;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_balance_response::SupplierBalanceResponse;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_balance_transaction_response::SupplierBalanceTransactionResponse;
use crate::features::finance::treasury::shared::utils::require_positive_amount;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(supplier_id): Params<String>,
) -> laravel::Result<Json<SupplierBalanceResponse>> {
    let supplier_id = parse_uuid(&supplier_id).map_err(FinanceError::into_http)?;
    let response = GetSupplierBalanceUseCase::new()
        .execute(supplier_id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn transactions(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(supplier_id): Params<String>,
    Query(query): Query<TransactionsQuery>,
) -> laravel::Result<Json<PageResponse<SupplierBalanceTransactionResponse>>> {
    let supplier_id = parse_uuid(&supplier_id).map_err(FinanceError::into_http)?;
    let page = query.page.unwrap_or(0).max(0);
    let size = query.size.unwrap_or(10);
    let response = GetSupplierBalanceUseCase::new()
        .transactions(supplier_id, page, size)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn advance(
    Authenticated(user): Authenticated<JwtUser>,
    Params(supplier_id): Params<String>,
    Json(request): Json<SupplierBalanceMovementRequest>,
) -> laravel::Result<Created<SupplierBalanceResponse>> {
    let supplier_id = parse_uuid(&supplier_id).map_err(FinanceError::into_http)?;
    let amount = require_positive_amount(request.amount, "Amount").map_err(FinanceError::into_http)?;
    let response = CreateSupplierAdvanceUseCase::new()
        .execute(supplier_id, amount, request.notes, Some(user.id))
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn refund(
    Authenticated(user): Authenticated<JwtUser>,
    Params(supplier_id): Params<String>,
    Json(request): Json<SupplierBalanceMovementRequest>,
) -> laravel::Result<Created<SupplierBalanceResponse>> {
    let supplier_id = parse_uuid(&supplier_id).map_err(FinanceError::into_http)?;
    let amount = require_positive_amount(request.amount, "Amount").map_err(FinanceError::into_http)?;
    let response = RefundSupplierBalanceUseCase::new()
        .execute(supplier_id, amount, request.notes, Some(user.id))
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}
