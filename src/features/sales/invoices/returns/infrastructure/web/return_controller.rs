use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::returns::application::create::request::create_return_request::CreateReturnRequest;
use crate::features::sales::invoices::returns::application::create::use_case::create_return_use_case::CreateReturnUseCase;
use crate::features::sales::invoices::returns::application::delete::use_case::delete_return_use_case::DeleteReturnUseCase;
use crate::features::sales::invoices::returns::application::dto::response::return_list_response::ReturnListResponse;
use crate::features::sales::invoices::returns::application::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::returns::application::get::use_case::get_return_by_id_use_case::GetReturnByIdUseCase;
use crate::features::sales::invoices::returns::application::list::use_case::get_all_returns_use_case::GetAllReturnsUseCase;
use crate::features::sales::invoices::returns::domain::exceptions::ReturnError;
use crate::features::sales::invoices::returns::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListReturnsQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub invoice_id: Option<Uuid>,
    pub search: Option<String>,
    pub return_type: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

fn to_http(error: ReturnError) -> laravel::Error {
    let status = match &error {
        ReturnError::NotFound(_) => 404,
        ReturnError::InvalidState(_) => 409,
        ReturnError::Validation(_) => 400,
        ReturnError::Infrastructure(_) => 500,
    };
    laravel::Error::new(status, error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        laravel::Error::new(400, ReturnError::Validation(format!("Invalid return id: {raw}")))
    })
}

fn repository() -> PostgresReturnRepository {
    PostgresReturnRepository::new()
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateReturnRequest>,
) -> laravel::Result<Created<ReturnResponse>> {
    let use_case = CreateReturnUseCase::new(repository());
    let response = use_case
        .execute(request, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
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

pub async fn get(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<ReturnResponse>> {
    let id = parse_id(id)?;
    let use_case = GetReturnByIdUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteReturnUseCase::new(repository());
    use_case
        .execute(id, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/returns", create);
    route.get("/returns", list);
    route.get("/returns/{id}", get);
    route.delete("/returns/{id}", delete);
}
