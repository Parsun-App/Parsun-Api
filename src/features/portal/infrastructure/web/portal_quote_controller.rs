use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;

use crate::features::portal::application::dto::request::{
    CancelPortalQuoteRequest, CreatePortalQuoteRequest, ListPortalQuotesQuery,
    PortalDocumentSummaryQuery, UpdatePortalQuoteRequest,
};
use crate::features::portal::application::dto::response::{
    PortalQuoteSummaryResponse, QuoteConvertedToOrderResponse, QuoteDetailResponse,
    QuoteListResponse,
};
use crate::features::portal::application::operations::use_case::{
    CancelPortalQuoteUseCase, ConvertPortalQuoteToOrderUseCase, CreatePortalQuoteUseCase,
    GetPortalQuoteUseCase, ListPortalQuotesUseCase, UpdatePortalQuoteUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, parse_id, repository, to_http};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn list_quotes(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListPortalQuotesQuery>,
) -> laravel::Result<Json<PageResponse<QuoteListResponse>>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalQuotesUseCase::new(repository());
    let response = use_case.execute_page(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_summary(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PortalDocumentSummaryQuery>,
) -> laravel::Result<Json<PortalQuoteSummaryResponse>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalQuotesUseCase::new(repository());
    let response = use_case.get_summary(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_quote(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<QuoteDetailResponse>> {
    let customer = customer_id(&user)?;
    let quote_id = parse_id(id)?;
    let use_case = GetPortalQuoteUseCase::new(repository());
    let response = use_case.execute(customer, quote_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn create_quote(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreatePortalQuoteRequest>,
) -> laravel::Result<Created<QuoteDetailResponse>> {
    let id = customer_id(&user)?;
    let use_case = CreatePortalQuoteUseCase::new(repository());
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn update_quote(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdatePortalQuoteRequest>,
) -> laravel::Result<Json<QuoteDetailResponse>> {
    let customer = customer_id(&user)?;
    let quote_id = parse_id(id)?;
    let use_case = UpdatePortalQuoteUseCase::new(repository());
    let response = use_case.execute(customer, quote_id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn cancel_quote(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelPortalQuoteRequest>,
) -> laravel::Result<NoContent> {
    let customer = customer_id(&user)?;
    let quote_id = parse_id(id)?;
    let use_case = CancelPortalQuoteUseCase::new(repository());
    use_case.execute(customer, quote_id, request).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn convert_to_order(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<QuoteConvertedToOrderResponse>> {
    let customer = customer_id(&user)?;
    let quote_id = parse_id(id)?;
    let use_case = ConvertPortalQuoteToOrderUseCase::new(repository());
    let response = use_case.execute(customer, quote_id).await.map_err(to_http)?;
    Ok(Json(response))
}
