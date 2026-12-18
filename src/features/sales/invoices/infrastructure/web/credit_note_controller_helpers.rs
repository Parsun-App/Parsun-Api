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
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: CreditNoteError) -> laravel::Error {
    let status = match &error {
        CreditNoteError::NotFound(_) => 404,
        CreditNoteError::InvalidState(_) => 409,
        CreditNoteError::Validation(_) => 400,
        CreditNoteError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CreditNoteError::Validation(format!("Invalid credit note id: {raw}")),
        )
    })
}

pub(crate) fn parse_invoice_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            CreditNoteError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> CreditNoteRepositoryAdapter {
    CreditNoteRepositoryAdapter::new()
}
