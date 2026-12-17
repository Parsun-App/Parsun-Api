use uuid::Uuid;

use crate::features::sales::invoices::debit_notes::application::create::use_case::create_debit_note_use_case::recalculate_invoice_status;
use crate::features::sales::invoices::debit_notes::domain::{
    exceptions::DebitNoteError,
    repository::debit_note_repository::DebitNoteRepository,
};

pub struct DeleteDebitNoteUseCase<R: DebitNoteRepository> {
    repository: R,
}

impl<R: DebitNoteRepository> DeleteDebitNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), DebitNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DebitNoteError::Validation(format!("Debit note not found: {id}")))?;
        let invoice_id = note.invoice_id();
        self.repository.delete(id).await?;
        recalculate_invoice_status(invoice_id).await?;
        Ok(())
    }
}
