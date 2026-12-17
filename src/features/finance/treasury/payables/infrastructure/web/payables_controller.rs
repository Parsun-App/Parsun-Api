use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::payables::application::customer_debt::use_case::get_supplier_debt_use_case::GetSupplierDebtUseCase;
use crate::features::finance::treasury::payables::application::customer_debt::use_case::search_supplier_debt_use_case::{SearchSupplierDebtQuery, SearchSupplierDebtUseCase};
use crate::features::finance::treasury::payables::application::dto::response::payable_payment_history_response::PayablePaymentHistoryResponse;
use crate::features::finance::treasury::payables::application::dto::response::payables_summary_response::PayablesSummaryResponse;
use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_list_response::SupplierDebtListResponse;
use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_summary_response::SupplierDebtSummaryResponse;
use crate::features::finance::treasury::payables::application::dto::response::supplier_purchase_debt_response::SupplierPurchaseDebtResponse;
use crate::features::finance::treasury::payables::application::payment_history::use_case::get_payable_payment_history_use_case::{
    GetPayablePaymentHistoryQuery, GetPayablePaymentHistoryUseCase, GetSupplierPaymentHistoryQuery,
};
use crate::features::finance::treasury::payables::application::summary::use_case::get_payables_summary_use_case::GetPayablesSummaryUseCase;
use crate::features::finance::treasury::payables::application::supplier_purchases::use_case::get_supplier_purchases_use_case::{GetSupplierPurchasesQuery, GetSupplierPurchasesUseCase};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_summary(
    Authenticated(_user): Authenticated<JwtUser>,
) -> laravel::Result<Json<PayablesSummaryResponse>> {
    let response = GetPayablesSummaryUseCase::new()
        .execute()
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_suppliers(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<SearchSupplierDebtQuery>,
) -> laravel::Result<Json<PageResponse<SupplierDebtListResponse>>> {
    let response = SearchSupplierDebtUseCase::new()
        .execute(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_supplier(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<SupplierDebtSummaryResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetSupplierDebtUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_supplier_purchases(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Query(query): Query<GetSupplierPurchasesQuery>,
) -> laravel::Result<Json<PageResponse<SupplierPurchaseDebtResponse>>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetSupplierPurchasesUseCase::new()
        .execute(id, query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_payment_history(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<GetPayablePaymentHistoryQuery>,
) -> laravel::Result<Json<PageResponse<PayablePaymentHistoryResponse>>> {
    let response = GetPayablePaymentHistoryUseCase::new()
        .execute(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_supplier_payment_history(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Query(query): Query<GetSupplierPaymentHistoryQuery>,
) -> laravel::Result<Json<PageResponse<PayablePaymentHistoryResponse>>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetPayablePaymentHistoryUseCase::new()
        .execute_supplier(id, query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}
