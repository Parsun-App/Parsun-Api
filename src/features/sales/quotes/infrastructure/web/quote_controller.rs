use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::quotes::application::cancel::request::cancel_quote_request::CancelQuoteRequest;
use crate::features::sales::quotes::application::cancel::use_case::cancel_quote_use_case::CancelQuoteUseCase;
use crate::features::sales::quotes::application::convert_to_invoice::request::convert_quote_to_invoice_request::ConvertQuoteToInvoiceRequest;
use crate::features::sales::quotes::application::convert_to_invoice::response::quote_converted_to_invoice_response::QuoteConvertedToInvoiceResponse;
use crate::features::sales::quotes::application::convert_to_invoice::use_case::convert_quote_to_invoice_use_case::ConvertQuoteToInvoiceUseCase;
use crate::features::sales::quotes::application::convert_to_order::response::quote_converted_to_order_response::QuoteConvertedToOrderResponse;
use crate::features::sales::quotes::application::convert_to_order::use_case::convert_quote_to_order_use_case::ConvertQuoteToOrderUseCase;
use crate::features::sales::quotes::application::create::request::create_quote_request::CreateQuoteRequest;
use crate::features::sales::quotes::application::create::use_case::create_quote_use_case::CreateQuoteUseCase;
use crate::features::sales::quotes::application::delete::use_case::delete_quote_use_case::DeleteQuoteUseCase;
use crate::features::sales::quotes::application::dto::response::quote_detail_response::QuoteDetailResponse;
use crate::features::sales::quotes::application::dto::response::quote_list_response::QuoteListResponse;
use crate::features::sales::quotes::application::dto::response::quote_warehouse_response::QuoteWarehouseResponse;
use crate::features::sales::quotes::application::get::use_case::get_quote_by_id_use_case::GetQuoteByIdUseCase;
use crate::features::sales::quotes::application::list::use_case::get_quotes_use_case::GetQuotesUseCase;
use crate::features::sales::quotes::application::update::request::update_quote_request::UpdateQuoteRequest;
use crate::features::sales::quotes::application::update::use_case::update_quote_use_case::UpdateQuoteUseCase;
use crate::features::sales::quotes::application::warehouses::use_case::get_warehouses_for_quote_use_case::GetWarehousesForQuoteUseCase;
use crate::features::sales::quotes::domain::exceptions::QuoteError;
use crate::features::sales::quotes::infrastructure::persistence::adapters::postgres_quote_repository_adapter::PostgresQuoteRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListQuotesQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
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

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct QuoteWarehousesQuery {
    pub customer_id: Uuid,
}

fn to_http(error: QuoteError) -> laravel::Error {
    let status = match &error {
        QuoteError::NotFound(_) => 404,
        QuoteError::State(_) => 409,
        QuoteError::Validation(_) => 400,
        QuoteError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, QuoteError::Validation(format!("Invalid quote id: {raw}")))
    })
}

fn repository() -> PostgresQuoteRepositoryAdapter {
    PostgresQuoteRepositoryAdapter::new()
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateQuoteRequest>,
) -> laravel::Result<Created<QuoteDetailResponse>> {
    let use_case = CreateQuoteUseCase::new(repository());
    let response = use_case.execute(request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListQuotesQuery>,
) -> laravel::Result<Json<PageResponse<QuoteListResponse>>> {
    let use_case = GetQuotesUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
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
) -> laravel::Result<Json<QuoteDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = GetQuoteByIdUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<UpdateQuoteRequest>,
) -> laravel::Result<Json<QuoteDetailResponse>> {
    let id = parse_id(id)?;
    let use_case = UpdateQuoteUseCase::new(repository());
    Ok(Json(use_case.execute(id, request).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteQuoteUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn cancel(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelQuoteRequest>,
) -> laravel::Result<StatusCode> {
    let id = parse_id(id)?;
    let use_case = CancelQuoteUseCase::new(repository());
    use_case.execute(id, request).await.map_err(to_http)?;
    Ok(StatusCode::OK)
}

pub async fn warehouses(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<QuoteWarehousesQuery>,
) -> laravel::Result<Json<Vec<QuoteWarehouseResponse>>> {
    let use_case = GetWarehousesForQuoteUseCase::new();
    Ok(Json(
        use_case.execute(query.customer_id).await.map_err(to_http)?,
    ))
}

pub async fn convert_to_order(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Created<QuoteConvertedToOrderResponse>> {
    let id = parse_id(id)?;
    let use_case = ConvertQuoteToOrderUseCase::new(repository());
    let response = use_case.execute(id, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn convert_to_invoice(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<ConvertQuoteToInvoiceRequest>,
) -> laravel::Result<Created<QuoteConvertedToInvoiceResponse>> {
    let id = parse_id(id)?;
    let use_case = ConvertQuoteToInvoiceUseCase::new(repository());
    let response = use_case
        .execute(id, request, user.id)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub fn protected_routes(route: &mut Router) {
    route.post("/quotes", create);
    route.get("/quotes", list);
    route.get("/quotes/warehouses", warehouses);
    route.get("/quotes/{id}", get);
    route.put("/quotes/{id}", update);
    route.delete("/quotes/{id}", delete);
    route.put("/quotes/{id}/cancel", cancel);
    route.post("/quotes/{id}/convert-to-order", convert_to_order);
    route.post("/quotes/{id}/convert-to-invoice", convert_to_invoice);
}
