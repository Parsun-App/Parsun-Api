use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::credit_notes::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::application::credit_notes::mappers::credit_note_mapper::CreditNoteMapper;
use crate::features::sales::invoices::domain::{
    exceptions::CreditNoteError, repository::credit_note_repository::CreditNoteRepository,
};

pub struct GetCreditNoteByIdUseCase<R: CreditNoteRepository> {
    repository: R,
}

impl<R: CreditNoteRepository> GetCreditNoteByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_global(&self, id: Uuid) -> Result<CreditNoteResponse, CreditNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CreditNoteError::NotFound(id))?;
        self.execute(note.invoice_id(), id).await
    }

    pub async fn execute(&self, invoice_id: Uuid, id: Uuid) -> Result<CreditNoteResponse, CreditNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CreditNoteError::NotFound(id))?;
        if note.invoice_id() != invoice_id {
            return Err(CreditNoteError::NotFound(id));
        }
        let invoice: Option<(String, String, String)> =
            db::query!("SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}")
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
