use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::application::debit_notes::create::request::create_debit_note_request::CreateDebitNoteRequest;
use crate::features::sales::invoices::application::debit_notes::create::use_case::create_debit_note_use_case::CreateDebitNoteUseCase;
use crate::features::sales::invoices::application::debit_notes::delete::use_case::delete_debit_note_use_case::DeleteDebitNoteUseCase;
use crate::features::sales::invoices::application::debit_notes::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::application::debit_notes::get::use_case::get_debit_note_by_id_use_case::GetDebitNoteByIdUseCase;
use crate::features::sales::invoices::application::debit_notes::list::use_case::get_debit_notes_use_case::GetDebitNotesUseCase;
use crate::features::sales::invoices::domain::exceptions::DebitNoteError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::debit_note_repository_adapter::DebitNoteRepositoryAdapter;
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
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, DebitNoteError::Validation(format!("Invalid debit note id: {raw}")))
    })
}

fn parse_invoice_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            DebitNoteError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

fn repository() -> DebitNoteRepositoryAdapter {
    DebitNoteRepositoryAdapter::new()
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Json(request): Json<CreateDebitNoteRequest>,
) -> laravel::Result<Created<DebitNoteResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = CreateDebitNoteUseCase::new(repository());
    let response = use_case
        .execute(invoice_id, request, user.id)
        .await
        .map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Query(query): Query<ListDebitNotesQuery>,
) -> laravel::Result<Json<PageResponse<DebitNoteResponse>>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = GetDebitNotesUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.customer_id,
            Some(invoice_id),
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
    Params((invoice_id, id)): Params<(String, String)>,
) -> laravel::Result<Json<DebitNoteResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = GetDebitNoteByIdUseCase::new(repository());
    Ok(Json(
        use_case
            .execute(invoice_id, id)
            .await
            .map_err(to_http)?,
    ))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params((invoice_id, id)): Params<(String, String)>,
) -> laravel::Result<NoContent> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = DeleteDebitNoteUseCase::new(repository());
    use_case
        .execute(invoice_id, id)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/invoices/{invoiceId}/debit-notes", create);
    route.get("/invoices/{invoiceId}/debit-notes", list);
    route.get("/invoices/{invoiceId}/debit-notes/{id}", get);
    route.delete("/invoices/{invoiceId}/debit-notes/{id}", delete);
}
