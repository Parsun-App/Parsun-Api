use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::payments::payable::application::approve::use_case::approve_supplier_payment_use_case::ApproveSupplierPaymentUseCase;
use crate::features::finance::treasury::payments::payable::application::create::use_case::register_supplier_payment_use_case::RegisterSupplierPaymentUseCase;
use crate::features::finance::treasury::payments::payable::application::delete::use_case::delete_supplier_payment_use_case::DeleteSupplierPaymentUseCase;
use crate::features::finance::treasury::payments::payable::application::dto::request::create_supplier_payment_request::CreateSupplierPaymentRequest;
use crate::features::finance::treasury::payments::payable::application::dto::request::pay_purchase_request::PayPurchaseRequest;
use crate::features::finance::treasury::payments::payable::application::dto::request::pay_supplier_debt_request::PaySupplierDebtRequest;
use crate::features::finance::treasury::payments::payable::application::dto::request::supplier_payment_decision_request::SupplierPaymentDecisionRequest;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_payment_response::SupplierPaymentResponse;
use crate::features::finance::treasury::payments::payable::application::list::use_case::list_supplier_payments_use_case::{ListSupplierPaymentsQuery, ListSupplierPaymentsUseCase};
use crate::features::finance::treasury::payments::payable::application::pay_purchase::use_case::pay_purchase_use_case::PayPurchaseUseCase;
use crate::features::finance::treasury::payments::payable::application::pay_supplier_debt::use_case::pay_supplier_debt_use_case::PaySupplierDebtUseCase;
use crate::features::finance::treasury::payments::payable::application::reject::use_case::reject_supplier_payment_use_case::RejectSupplierPaymentUseCase;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Valid(request): Valid<CreateSupplierPaymentRequest>,
) -> laravel::Result<Created<SupplierPaymentResponse>> {
    let response = RegisterSupplierPaymentUseCase::new()
        .execute(request, Some(user.id), &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Created(response))
}

pub async fn pay_purchase(
    Authenticated(user): Authenticated<JwtUser>,
    Params(purchase_id): Params<String>,
    Valid(request): Valid<PayPurchaseRequest>,
) -> laravel::Result<Json<SupplierPaymentResponse>> {
    let purchase_id = parse_uuid(&purchase_id).map_err(FinanceError::into_http)?;
    let response = PayPurchaseUseCase::new()
        .execute(purchase_id, request, Some(user.id), &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn pay_all(
    Authenticated(user): Authenticated<JwtUser>,
    Params(supplier_id): Params<String>,
    Valid(request): Valid<PaySupplierDebtRequest>,
) -> laravel::Result<Json<SupplierPaymentResponse>> {
    let supplier_id = parse_uuid(&supplier_id).map_err(FinanceError::into_http)?;
    let response = PaySupplierDebtUseCase::new()
        .execute(supplier_id, request, Some(user.id), &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn pay_partial(
    Authenticated(user): Authenticated<JwtUser>,
    Params(supplier_id): Params<String>,
    Valid(request): Valid<PaySupplierDebtRequest>,
) -> laravel::Result<Json<SupplierPaymentResponse>> {
    let supplier_id = parse_uuid(&supplier_id).map_err(FinanceError::into_http)?;
    let response = PaySupplierDebtUseCase::new()
        .execute(supplier_id, request, Some(user.id), &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn approve(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<SupplierPaymentDecisionRequest>,
) -> laravel::Result<Json<SupplierPaymentResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let reason = request.reason.unwrap_or_default();
    let response = ApproveSupplierPaymentUseCase::new()
        .execute(id, reason, Some(user.id), &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn reject(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<SupplierPaymentDecisionRequest>,
) -> laravel::Result<Json<SupplierPaymentResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let reason = request.reason.unwrap_or_default();
    let response = RejectSupplierPaymentUseCase::new()
        .execute(id, reason, Some(user.id), &user.email)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_all(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListSupplierPaymentsQuery>,
) -> laravel::Result<Json<PageResponse<SupplierPaymentResponse>>> {
    let response = ListSupplierPaymentsUseCase::new()
        .execute_page(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    DeleteSupplierPaymentUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(NoContent)
}
