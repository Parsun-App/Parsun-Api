use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::credit_notes::application::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::credit_notes::application::mappers::credit_note_mapper::CreditNoteMapper;
use crate::features::sales::invoices::credit_notes::domain::{
    exceptions::CreditNoteError,
    repository::credit_note_repository::CreditNoteRepository,
};

pub struct GetCreditNoteByIdUseCase<R: CreditNoteRepository> {
    repository: R,
}

impl<R: CreditNoteRepository> GetCreditNoteByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<CreditNoteResponse, CreditNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| CreditNoteError::Validation(format!("Credit note not found: {id}")))?;
        let invoice_id = note.invoice_id();
        let invoice: Option<(String, String, String)> = db::query!(
            "SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        let (invoice_number, customer_name, customer_rif) = match invoice {
            Some((number, name, rif)) => (Some(number), Some(name), Some(rif)),
            None => (None, None, None),
        };
        Ok(CreditNoteMapper::to_response(
            &note,
            customer_name,
            customer_rif,
            invoice_number,
        ))
    }
}
