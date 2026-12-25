use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::debit_notes::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::application::debit_notes::mappers::debit_note_mapper::DebitNoteMapper;
use crate::features::sales::invoices::domain::{
    exceptions::DebitNoteError, repository::debit_note_repository::DebitNoteRepository,
};

pub struct GetDebitNoteByIdUseCase<R: DebitNoteRepository> {
    repository: R,
}

impl<R: DebitNoteRepository> GetDebitNoteByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_global(&self, id: Uuid) -> Result<DebitNoteResponse, DebitNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(DebitNoteError::NotFound(id))?;
        self.execute(note.invoice_id(), id).await
    }

    pub async fn execute(&self, invoice_id: Uuid, id: Uuid) -> Result<DebitNoteResponse, DebitNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(DebitNoteError::NotFound(id))?;
        if note.invoice_id() != invoice_id {
            return Err(DebitNoteError::NotFound(id));
        }
        let invoice: Option<(String, String, String)> =
            db::query!("SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}")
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
