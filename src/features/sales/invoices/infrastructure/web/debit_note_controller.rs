use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::debit_note_controller_helpers::*;
use crate::features::sales::invoices::application::debit_notes::create::request::create_debit_note_request::CreateDebitNoteRequest;
use crate::features::sales::invoices::application::debit_notes::create::use_case::create_debit_note_use_case::CreateDebitNoteUseCase;
use crate::features::sales::invoices::application::debit_notes::delete::use_case::delete_debit_note_use_case::DeleteDebitNoteUseCase;
use crate::features::sales::invoices::application::debit_notes::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::application::debit_notes::get::use_case::get_debit_note_by_id_use_case::GetDebitNoteByIdUseCase;
use crate::features::sales::invoices::application::debit_notes::list::use_case::get_debit_notes_use_case::GetDebitNotesUseCase;
pub use crate::features::sales::invoices::application::dto::query::debit_note_query::ListDebitNotesQuery;
use crate::features::sales::invoices::domain::exceptions::DebitNoteError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::debit_note_repository_adapter::DebitNoteRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Json(request): Json<CreateDebitNoteRequest>,
) -> laravel::Result<Created<DebitNoteResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = CreateDebitNoteUseCase::new(repository());
    let response = use_case.execute(invoice_id, request, user.id).await.map_err(to_http)?;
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
    Ok(Json(use_case.execute(invoice_id, id).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params((invoice_id, id)): Params<(String, String)>,
) -> laravel::Result<NoContent> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = DeleteDebitNoteUseCase::new(repository());
    use_case.execute(invoice_id, id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn create_standalone(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateDebitNoteRequest>,
) -> laravel::Result<Created<DebitNoteResponse>> {
    let invoice_id = request.invoice_id.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            DebitNoteError::Validation("Invoice is required".into()),
        )
    })?;
    let use_case = CreateDebitNoteUseCase::new(repository());
    let response = use_case.execute(invoice_id, request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListDebitNotesQuery>,
) -> laravel::Result<Json<PageResponse<DebitNoteResponse>>> {
    let use_case = GetDebitNotesUseCase::new(repository());
    let response = use_case
        .execute_page(
            query.date_from,
            query.date_to,
            query.customer_id,
            None,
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

pub async fn get_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<DebitNoteResponse>> {
    let id = parse_id(id)?;
    let use_case = GetDebitNoteByIdUseCase::new(repository());
    Ok(Json(use_case.execute_global(id).await.map_err(to_http)?))
}

pub async fn delete_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteDebitNoteUseCase::new(repository());
    use_case.execute_global(id).await.map_err(to_http)?;
    Ok(NoContent)
}


pub fn protected_routes(route: &mut Router) {
    route.post("/invoices/{invoiceId}/debit-notes", create);
    route.get("/invoices/{invoiceId}/debit-notes", list);
    route.get("/invoices/{invoiceId}/debit-notes/{id}", get);
    route.delete("/invoices/{invoiceId}/debit-notes/{id}", delete);
}
