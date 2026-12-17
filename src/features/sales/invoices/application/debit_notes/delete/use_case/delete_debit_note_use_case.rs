use uuid::Uuid;

use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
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

    pub async fn execute(&self, invoice_id: Uuid, id: Uuid) -> Result<(), DebitNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(DebitNoteError::NotFound(id))?;
        if note.invoice_id() != invoice_id {
            return Err(DebitNoteError::NotFound(id));
        }
        self.repository.delete(id).await?;
        recalculate_invoice_status(invoice_id)
            .await
            .map_err(DebitNoteError::from)?;
        Ok(())
    }
}
