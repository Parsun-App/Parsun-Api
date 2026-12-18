use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::finance::treasury::shared::error::{parse_uuid, FinanceError};
use crate::features::finance::treasury::receivables::application::customer_debt::use_case::get_customer_debt_use_case::GetCustomerDebtUseCase;
use crate::features::finance::treasury::receivables::application::customer_debt::use_case::search_customer_debt_use_case::{SearchCustomerDebtQuery, SearchCustomerDebtUseCase};
use crate::features::finance::treasury::receivables::application::customer_invoices::use_case::get_customer_invoices_use_case::{GetCustomerInvoicesQuery, GetCustomerInvoicesUseCase};
use crate::features::finance::treasury::receivables::application::dto::response::customer_debt_list_response::CustomerDebtListResponse;
use crate::features::finance::treasury::receivables::application::dto::response::customer_debt_summary_response::CustomerDebtSummaryResponse;
use crate::features::finance::treasury::receivables::application::dto::response::customer_invoice_debt_response::CustomerInvoiceDebtResponse;
use crate::features::finance::treasury::receivables::application::dto::response::pending_payment_response::PendingPaymentResponse;
use crate::features::finance::treasury::receivables::application::dto::response::receivables_summary_response::ReceivablesSummaryResponse;
use crate::features::finance::treasury::receivables::application::payment_history::use_case::get_payment_history_use_case::{
    GetCustomerPaymentHistoryQuery, GetPaymentHistoryQuery, GetPaymentHistoryUseCase,
    GetPendingPaymentsUseCase,
};
use crate::features::finance::treasury::receivables::application::summary::use_case::get_receivables_summary_use_case::GetReceivablesSummaryUseCase;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn get_summary(
    Authenticated(_user): Authenticated<JwtUser>,
) -> laravel::Result<Json<ReceivablesSummaryResponse>> {
    let response = GetReceivablesSummaryUseCase::new()
        .execute()
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_customers_with_debt(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<SearchCustomerDebtQuery>,
) -> laravel::Result<Json<PageResponse<CustomerDebtListResponse>>> {
    let response = SearchCustomerDebtUseCase::new()
        .execute(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_customer_debt(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<CustomerDebtSummaryResponse>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetCustomerDebtUseCase::new()
        .execute(id)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_customer_invoices(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Query(query): Query<GetCustomerInvoicesQuery>,
) -> laravel::Result<Json<PageResponse<CustomerInvoiceDebtResponse>>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetCustomerInvoicesUseCase::new()
        .execute(id, query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_pending_payments(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<GetPaymentHistoryQuery>,
) -> laravel::Result<Json<PageResponse<PendingPaymentResponse>>> {
    let response = GetPendingPaymentsUseCase::new()
        .execute(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_payment_history(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<GetPaymentHistoryQuery>,
) -> laravel::Result<Json<PageResponse<PendingPaymentResponse>>> {
    let response = GetPaymentHistoryUseCase::new()
        .execute(query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}

pub async fn get_customer_payment_history(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Query(query): Query<GetCustomerPaymentHistoryQuery>,
) -> laravel::Result<Json<PageResponse<PendingPaymentResponse>>> {
    let id = parse_uuid(&id).map_err(FinanceError::into_http)?;
    let response = GetPaymentHistoryUseCase::new()
        .execute_customer(id, query)
        .await
        .map_err(FinanceError::into_http)?;
    Ok(Json(response))
}
