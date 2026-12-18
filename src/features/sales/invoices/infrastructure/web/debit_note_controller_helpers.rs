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
use laravel::auth::Authenticated;
use laravel::http::{Created, Json, NoContent};
use laravel::prelude::*;
use uuid::Uuid;

pub(crate) fn to_http(error: DebitNoteError) -> laravel::Error {
    let status = match &error {
        DebitNoteError::NotFound(_) => 404,
        DebitNoteError::InvalidState(_) => 409,
        DebitNoteError::Validation(_) => 400,
        DebitNoteError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            DebitNoteError::Validation(format!("Invalid debit note id: {raw}")),
        )
    })
}

pub(crate) fn parse_invoice_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            DebitNoteError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}

pub(crate) fn repository() -> DebitNoteRepositoryAdapter {
    DebitNoteRepositoryAdapter::new()
}
