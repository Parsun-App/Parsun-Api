use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::application::returns::create::request::create_return_request::CreateReturnRequest;
use crate::features::sales::invoices::application::returns::create::use_case::create_return_use_case::CreateReturnUseCase;
use crate::features::sales::invoices::application::returns::delete::use_case::delete_return_use_case::DeleteReturnUseCase;
use crate::features::sales::invoices::application::returns::dto::response::return_list_response::ReturnListResponse;
use crate::features::sales::invoices::application::returns::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::application::returns::get::use_case::get_return_by_id_use_case::GetReturnByIdUseCase;
use crate::features::sales::invoices::application::returns::list::use_case::get_all_returns_use_case::GetAllReturnsUseCase;
use crate::features::sales::invoices::domain::exceptions::ReturnError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::postgres_return_repository::PostgresReturnRepository;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListReturnsQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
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
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, ReturnError::Validation(format!("Invalid return id: {raw}")))
    })
}

fn parse_invoice_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            ReturnError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

fn repository() -> PostgresReturnRepository {
    PostgresReturnRepository::new()
}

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
    Ok(Json(
        use_case
            .execute(invoice_id, id)
            .await
            .map_err(to_http)?,
    ))
}

pub async fn delete(
    Authenticated(user): Authenticated<JwtUser>,
    Params((invoice_id, id)): Params<(String, String)>,
) -> laravel::Result<NoContent> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = DeleteReturnUseCase::new(repository());
    use_case
        .execute(invoice_id, id, user.id, "User")
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/invoices/{invoiceId}/returns", create);
    route.get("/invoices/{invoiceId}/returns", list);
    route.get("/invoices/{invoiceId}/returns/{id}", get);
    route.delete("/invoices/{invoiceId}/returns/{id}", delete);
}
