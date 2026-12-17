use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

use crate::features::sales::invoices::application::credit_notes::create::request::create_credit_note_request::CreateCreditNoteRequest;
use crate::features::sales::invoices::application::credit_notes::create::use_case::create_credit_note_use_case::CreateCreditNoteUseCase;
use crate::features::sales::invoices::application::credit_notes::delete::use_case::delete_credit_note_use_case::DeleteCreditNoteUseCase;
use crate::features::sales::invoices::application::credit_notes::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::application::credit_notes::get::use_case::get_credit_note_by_id_use_case::GetCreditNoteByIdUseCase;
use crate::features::sales::invoices::application::credit_notes::list::use_case::get_credit_notes_use_case::GetCreditNotesUseCase;
use crate::features::sales::invoices::domain::exceptions::CreditNoteError;
use crate::features::sales::invoices::infrastructure::persistence::adapters::credit_note_repository_adapter::CreditNoteRepositoryAdapter;
use crate::shared::dto::PageResponse;
use crate::shared::infrastructure::security::JwtUser;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListCreditNotesQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

fn to_http(error: CreditNoteError) -> laravel::Error {
    let status = match &error {
        CreditNoteError::NotFound(_) => 404,
        CreditNoteError::InvalidState(_) => 409,
        CreditNoteError::Validation(_) => 400,
        CreditNoteError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(400, CreditNoteError::Validation(format!("Invalid credit note id: {raw}")))
    })
}

fn parse_invoice_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CreditNoteError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

fn repository() -> CreditNoteRepositoryAdapter {
    CreditNoteRepositoryAdapter::new()
}

pub async fn create(
    Authenticated(user): Authenticated<JwtUser>,
    Params(invoice_id): Params<String>,
    Json(request): Json<CreateCreditNoteRequest>,
) -> laravel::Result<Created<CreditNoteResponse>> {
    let invoice_id = parse_invoice_id(invoice_id)?;
    let use_case = CreateCreditNoteUseCase::new(repository());
    let response = use_case
        .execute(invoice_id, request, user.id)
        .await
        .map_err(to_http)?;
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
    let use_case = DeleteCreditNoteUseCase::new(repository());
    use_case
        .execute(invoice_id, id)
        .await
        .map_err(to_http)?;
    Ok(NoContent)
}

pub fn protected_routes(route: &mut Router) {
    route.post("/invoices/{invoiceId}/credit-notes", create);
    route.get("/invoices/{invoiceId}/credit-notes", list);
    route.get("/invoices/{invoiceId}/credit-notes/{id}", get);
    route.delete("/invoices/{invoiceId}/credit-notes/{id}", delete);
}
