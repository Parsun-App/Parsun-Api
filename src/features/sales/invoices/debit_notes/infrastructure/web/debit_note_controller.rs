use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::debit_notes::application::create::request::create_debit_note_request::CreateDebitNoteRequest;
use crate::features::sales::invoices::debit_notes::application::create::use_case::create_debit_note_use_case::CreateDebitNoteUseCase;
use crate::features::sales::invoices::debit_notes::application::delete::use_case::delete_debit_note_use_case::DeleteDebitNoteUseCase;
use crate::features::sales::invoices::debit_notes::application::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::debit_notes::application::get::use_case::get_debit_note_by_id_use_case::GetDebitNoteByIdUseCase;
use crate::features::sales::invoices::debit_notes::application::list::use_case::get_debit_notes_use_case::GetDebitNotesUseCase;
use crate::features::sales::invoices::debit_notes::domain::exceptions::DebitNoteError;
use crate::features::sales::invoices::debit_notes::infrastructure::persistence::adapters::debit_note_repository_adapter::DebitNoteRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListDebitNotesQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

fn to_http(error: DebitNoteError) -> laravel::Error {
    let status = match &error {
        DebitNoteError::NotFound(_) => 404,
        DebitNoteError::InvalidState(_) => 409,
        DebitNoteError::Validation(_) => 400,
        DebitNoteError::Infrastructure(_) => 500,
    };
    laravel::Error::new(status, error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        laravel::Error::new(400, DebitNoteError::Validation(format!("Invalid debit note id: {raw}")))
    })
}

fn repository() -> DebitNoteRepositoryAdapter {
    DebitNoteRepositoryAdapter::new()
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateDebitNoteRequest>,
) -> laravel::Result<Created<DebitNoteResponse>> {
    let use_case = CreateDebitNoteUseCase::new(repository());
    let response = use_case.execute(request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListDebitNotesQuery>,
) -> laravel::Result<Json<PageResponse<DebitNoteResponse>>> {
    let use_case = GetDebitNotesUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.customer_id,
            query.search,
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
) -> laravel::Result<Json<DebitNoteResponse>> {
    let id = parse_id(id)?;
    let use_case = GetDebitNoteByIdUseCase::new(repository());
    Ok(Json(use_case.execute(id).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteDebitNoteUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/debit-notes", create);
    route.get("/debit-notes", list);
    route.get("/debit-notes/{id}", get);
    route.delete("/debit-notes/{id}", delete);
}
