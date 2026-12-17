use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::debit_notes::application::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::debit_notes::application::mappers::debit_note_mapper::DebitNoteMapper;
use crate::features::sales::invoices::debit_notes::domain::{
    exceptions::DebitNoteError,
    repository::debit_note_repository::DebitNoteRepository,
};

pub struct GetDebitNoteByIdUseCase<R: DebitNoteRepository> {
    repository: R,
}

impl<R: DebitNoteRepository> GetDebitNoteByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<DebitNoteResponse, DebitNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DebitNoteError::Validation(format!("Debit note not found: {id}")))?;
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
        Ok(DebitNoteMapper::to_response(
            &note,
            customer_name,
            customer_rif,
            invoice_number,
        ))
    }
}
