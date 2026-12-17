use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::prelude::*;

use crate::features::portal::application::dto::request::ListPortalInvoicesQuery;
use crate::features::portal::application::dto::response::{
    InvoiceDetailResponse, PortalInvoiceListResponse, PortalInvoiceSummaryResponse,
};
use crate::features::portal::application::operations::use_case::{
    GetPortalInvoiceUseCase, ListPortalInvoicesUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, parse_id, repository, to_http};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn list_invoices(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListPortalInvoicesQuery>,
) -> laravel::Result<Json<PageResponse<PortalInvoiceListResponse>>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalInvoicesUseCase::new(repository());
    let response = use_case.execute_page(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_invoice(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<InvoiceDetailResponse>> {
    let customer = customer_id(&user)?;
    let invoice_id = parse_id(id)?;
    let use_case = GetPortalInvoiceUseCase::new(repository());
    let response = use_case.execute(customer, invoice_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_summary(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<PortalInvoiceSummaryResponse>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalInvoicesUseCase::new(repository());
    let response = use_case.get_summary(id).await.map_err(to_http)?;
    Ok(Json(response))
}
