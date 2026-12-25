use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::return_controller_helpers::*;
pub use crate::features::sales::invoices::application::dto::query::return_query::ListReturnsQuery;
use crate::features::sales::invoices::application::returns::create::request::create_return_request::CreateReturnRequest;
use crate::features::sales::invoices::application::returns::create::use_case::create_return_use_case::CreateReturnUseCase;
use crate::features::sales::invoices::application::returns::cancel::request::cancel_return_request::CancelReturnRequest;
use crate::features::sales::invoices::application::returns::cancel::use_case::cancel_return_use_case::CancelReturnUseCase;
use crate::features::sales::invoices::application::returns::dto::response::return_list_response::ReturnListResponse;
use crate::features::sales::invoices::application::returns::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::application::returns::get::use_case::get_return_by_id_use_case::GetReturnByIdUseCase;
use crate::features::sales::invoices::application::returns::list::use_case::get_all_returns_use_case::GetAllReturnsUseCase;
use crate::features::sales::invoices::domain::exceptions::ReturnError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Json(request): Json<CreateReturnRequest>,
) -> laravel::Result<Created<ReturnResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = CreateReturnUseCase::new(repository());
    let response = use_case
        .execute(invoice_id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Query(query): Query<ListReturnsQuery>,
) -> laravel::Result<Json<PageResponse<ReturnListResponse>>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = GetAllReturnsUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.customer_id,
            Some(invoice_id),
            query.search,
            query.return_type,
            query.page.unwrap_or(0),
            query.size.unwrap_or(10),
            query.order_by,
            query.order_dir,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params((invoice_id, id)): Params<(String, String)>,
) -> laravel::Result<Json<ReturnResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = GetReturnByIdUseCase::new(repository());
    Ok(Json(use_case.execute(invoice_id, id).await.map_err(to_http)?))
}

pub async fn cancel(
    Authenticated(user): Authenticated<JwtUser>,
    Params((invoice_id, id)): Params<(String, String)>,
    Json(request): Json<CancelReturnRequest>,
) -> laravel::Result<NoContent> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = CancelReturnUseCase::new(repository());
    use_case
        .execute(invoice_id, id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub async fn create_standalone(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateReturnRequest>,
) -> laravel::Result<Created<ReturnResponse>> {
    let invoice_id = request.invoice_id.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            ReturnError::Validation("Invoice is required".into()),
        )
    })?;
    let use_case = CreateReturnUseCase::new(repository());
    let response = use_case
        .execute(invoice_id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListReturnsQuery>,
) -> laravel::Result<Json<PageResponse<ReturnListResponse>>> {
    let use_case = GetAllReturnsUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.customer_id,
            query.invoice_id,
            query.search,
            query.return_type,
            query.page.unwrap_or(0),
            query.size.unwrap_or(10),
            query.order_by,
            query.order_dir,
        )
        .await
        .map_err(to_http)?;
    Ok(Json(response))
}

pub async fn get_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<ReturnResponse>> {
    let id = parse_id(id)?;
    let use_case = GetReturnByIdUseCase::new(repository());
    Ok(Json(use_case.execute_global(id).await.map_err(to_http)?))
}

pub async fn cancel_global(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
    Json(request): Json<CancelReturnRequest>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = CancelReturnUseCase::new(repository());
    use_case
        .execute_global(id, request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}


pub fn protected_routes(route: &mut Router) {
    route.post("/invoices/{invoiceId}/returns", create);
    route.get("/invoices/{invoiceId}/returns", list);
    route.get("/invoices/{invoiceId}/returns/{id}", get);
    route.put("/invoices/{invoiceId}/returns/{id}/cancel", cancel);
}
