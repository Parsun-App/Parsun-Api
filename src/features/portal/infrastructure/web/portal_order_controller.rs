use laravel::auth::Authenticated;
use laravel::http::{Created, Json};
use laravel::prelude::*;

use crate::features::portal::application::dto::request::{
    CancelPortalOrderRequest, CreatePortalOrderRequest, ListPortalOrdersQuery,
    PortalDocumentSummaryQuery, UpdatePortalOrderRequest,
};
use crate::features::portal::application::dto::response::{
    OrderDetailResponse, OrderListResponse, PortalOrderSummaryResponse,
};
use crate::features::portal::application::operations::use_case::{
    CancelPortalOrderUseCase, ConfirmPortalOrderUseCase, CreatePortalOrderUseCase,
    GetPortalOrderUseCase, ListPortalOrdersUseCase, UpdatePortalOrderUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, parse_id, repository, to_http};
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn list_orders(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListPortalOrdersQuery>,
) -> laravel::Result<Json<PageResponse<OrderListResponse>>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalOrdersUseCase::new(repository());
    let response = use_case.execute_page(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_summary(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<PortalDocumentSummaryQuery>,
) -> laravel::Result<Json<PortalOrderSummaryResponse>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalOrdersUseCase::new(repository());
    let response = use_case.get_summary(id, query).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_order(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let customer = customer_id(&user)?;
    let order_id = parse_id(id)?;
    let repo = repository();
    let use_case = GetPortalOrderUseCase::new(&repo);
    let response = use_case.execute(customer, order_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn create_order(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreatePortalOrderRequest>,
) -> laravel::Result<Created<OrderDetailResponse>> {
    let id = customer_id(&user)?;
    let use_case = CreatePortalOrderUseCase::new(repository());
    let response = use_case.execute(id, request).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn update_order(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdatePortalOrderRequest>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let customer = customer_id(&user)?;
    let order_id = parse_id(id)?;
    let use_case = UpdatePortalOrderUseCase::new(repository());
    let response = use_case.execute(customer, order_id, request).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn confirm_order(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let customer = customer_id(&user)?;
    let order_id = parse_id(id)?;
    let use_case = ConfirmPortalOrderUseCase::new(repository());
    let response = use_case.execute(customer, order_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn cancel_order(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelPortalOrderRequest>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let customer = customer_id(&user)?;
    let order_id = parse_id(id)?;
    let use_case = CancelPortalOrderUseCase::new(repository());
    let response = use_case.execute(customer, order_id, request).await.map_err(to_http)?;
    Ok(Json(response))
}
