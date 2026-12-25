use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use super::credit_note_controller_helpers::*;
use crate::features::sales::invoices::application::credit_notes::create::request::create_credit_note_request::CreateCreditNoteRequest;
use crate::features::sales::invoices::application::credit_notes::create::use_case::create_credit_note_use_case::CreateCreditNoteUseCase;
use crate::features::sales::invoices::application::credit_notes::delete::use_case::delete_credit_note_use_case::DeleteCreditNoteUseCase;
use crate::features::sales::invoices::application::credit_notes::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::application::credit_notes::get::use_case::get_credit_note_by_id_use_case::GetCreditNoteByIdUseCase;
use crate::features::sales::invoices::application::credit_notes::list::use_case::get_credit_notes_use_case::GetCreditNotesUseCase;
pub use crate::features::sales::invoices::application::dto::query::credit_note_query::ListCreditNotesQuery;
use crate::features::sales::invoices::domain::exceptions::CreditNoteError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::credit_note_repository_adapter::CreditNoteRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Json(request): Json<CreateCreditNoteRequest>,
) -> laravel::Result<Created<CreditNoteResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = CreateCreditNoteUseCase::new(repository());
    let response = use_case.execute(invoice_id, request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Query(query): Query<ListCreditNotesQuery>,
) -> laravel::Result<Json<PageResponse<CreditNoteResponse>>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = GetCreditNotesUseCase::new(repository());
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
) -> laravel::Result<Json<CreditNoteResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = GetCreditNoteByIdUseCase::new(repository());
    Ok(Json(use_case.execute(invoice_id, id).await.map_err(to_http)?))
}

pub async fn delete(
    Authenticated(_user): Authenticated<JwtUser>,
    Params((invoice_id, id)): Params<(String, String)>,
) -> laravel::Result<NoContent> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let id = parse_id(id)?;
    let use_case = DeleteCreditNoteUseCase::new(repository());
    use_case.execute(invoice_id, id).await.map_err(to_http)?;
    Ok(NoContent)
}

pub async fn create_standalone(
    Authenticated(user): Authenticated<JwtUser>,
    Json(request): Json<CreateCreditNoteRequest>,
) -> laravel::Result<Created<CreditNoteResponse>> {
    let invoice_id = request.invoice_id.ok_or_else(|| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CreditNoteError::Validation("Invoice is required".into()),
        )
    })?;
    let use_case = CreateCreditNoteUseCase::new(repository());
    let response = use_case.execute(invoice_id, request, user.id).await.map_err(to_http)?;
    Ok(Created(response))
}

pub async fn list_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Query(query): Query<ListCreditNotesQuery>,
) -> laravel::Result<Json<PageResponse<CreditNoteResponse>>> {
    let use_case = GetCreditNotesUseCase::new(repository());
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
) -> laravel::Result<Json<CreditNoteResponse>> {
    let id = parse_id(id)?;
    let use_case = GetCreditNoteByIdUseCase::new(repository());
    Ok(Json(use_case.execute_global(id).await.map_err(to_http)?))
}

pub async fn delete_global(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<NoContent> {
    let id = parse_id(id)?;
    let use_case = DeleteCreditNoteUseCase::new(repository());
    use_case.execute_global(id).await.map_err(to_http)?;
    Ok(NoContent)
}


pub fn protected_routes(route: &mut Router) {
    route.post("/invoices/{invoiceId}/credit-notes", create);
    route.get("/invoices/{invoiceId}/credit-notes", list);
    route.get("/invoices/{invoiceId}/credit-notes/{id}", get);
    route.delete("/invoices/{invoiceId}/credit-notes/{id}", delete);
}
