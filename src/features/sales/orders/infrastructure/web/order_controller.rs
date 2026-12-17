use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::orders::application::cancel::request::cancel_order_request::CancelOrderRequest;
use crate::features::sales::orders::application::cancel::use_case::cancel_order_use_case::CancelOrderUseCase;
use crate::features::sales::orders::application::confirm::use_case::confirm_order_use_case::ConfirmOrderUseCase;
use crate::features::sales::orders::application::convert_to_invoice::request::convert_to_invoice_request::ConvertToInvoiceRequest;
use crate::features::sales::orders::application::convert_to_invoice::response::convert_to_invoice_response::ConvertToInvoiceResponse;
use crate::features::sales::orders::application::convert_to_invoice::use_case::convert_to_invoice_use_case::ConvertToInvoiceUseCase;
use crate::features::sales::orders::application::create::request::create_order_request::CreateOrderRequest;
use crate::features::sales::orders::application::create::use_case::create_order_use_case::CreateOrderUseCase;
use crate::features::sales::orders::application::delete::use_case::delete_order_use_case::DeleteOrderUseCase;
use crate::features::sales::orders::application::dto::response::order_detail_response::OrderDetailResponse;
use crate::features::sales::orders::application::dto::response::order_list_response::OrderListResponse;
use crate::features::sales::orders::application::get::use_case::get_order_by_id_use_case::GetOrderByIdUseCase;
use crate::features::sales::orders::application::list::use_case::get_orders_use_case::GetOrdersUseCase;
use crate::features::sales::orders::application::update::request::update_order_request::UpdateOrderRequest;
use crate::features::sales::orders::application::update::use_case::update_order_use_case::UpdateOrderUseCase;
use crate::features::sales::orders::domain::exceptions::OrderError;
use crate::features::sales::orders::infrastructure::persistence::adapters::order_repository_adapter::OrderRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListOrdersQuery {
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub customer_id: Option<Uuid>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

fn to_http(error: OrderError) -> laravel::Error {
    let status = match &error {
        OrderError::NotFound(_) => 404,
        OrderError::InvalidState(_) => 409,
        OrderError::Validation(_) => 400,
        OrderError::CannotDelete(_, _) => 409,
        OrderError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, OrderError::Validation(format!("Invalid order id: {raw}")))
    })
}

fn repository() -> OrderRepositoryAdapter {
    OrderRepositoryAdapter::new()
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateOrderRequest>,
) -> laravel::Result<Created<OrderDetailResponse>> {
    let use_case = CreateOrderUseCase::new(repository());
    let response = use_case.execute(request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListOrdersQuery>,
) -> laravel::Result<Json<PageResponse<OrderListResponse>>> {
    let use_case = GetOrdersUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.from_date,
            query.to_date,
            query.customer_id,
            query.status,
            query.product_id,
            query.category_id,
            query.search,
            query.page.unwrap_or(0),
            query.size.unwrap_or(10),
            query.order_by,
            query.order_dir,
            query.action,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetOrderByIdUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateOrderRequest>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdateOrderUseCase::new(repository());
    Ok(Json(use_case.execute(id, request).await.map_err(to_http)?))
}

pub async fn confirm(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = ConfirmOrderUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn cancel(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelOrderRequest>,
) -> laravel::Result<Json<OrderDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = CancelOrderUseCase::new(repository());
    Ok(Json(use_case.execute(id, request).await.map_err(to_http)?))
}

pub async fn convert_to_invoice(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<ConvertToInvoiceRequest>,
) -> laravel::Result<Json<ConvertToInvoiceResponse>> {
    let id = parse_id(id)?;
    let use_case = ConvertToInvoiceUseCase::new(repository());
    Ok(Json(
        use_case
            .execute(id, request, user.id)
            .await
            .map_err(to_http)?,
    ))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteOrderUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/orders", create);
    route.get("/orders", list);
    route.get("/orders/{id}", get);
    route.put("/orders/{id}", update);
    route.put("/orders/{id}/confirm", confirm);
    route.put("/orders/{id}/cancel", cancel);
    route.post("/orders/{id}/convert-to-invoice", convert_to_invoice);
    route.delete("/orders/{id}", delete);
}
