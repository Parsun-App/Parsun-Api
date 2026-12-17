use uuid::Uuid;

use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
    exceptions::CreditNoteError,
    repository::credit_note_repository::CreditNoteRepository,
};

pub struct DeleteCreditNoteUseCase<R: CreditNoteRepository> {
    repository: R,
}

impl<R: CreditNoteRepository> DeleteCreditNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, invoice_id: Uuid, id: Uuid) -> Result<(), CreditNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CreditNoteError::NotFound(id))?;
        if note.invoice_id() != invoice_id {
            return Err(CreditNoteError::NotFound(id));
        }
        self.repository.delete(id).await?;
        recalculate_invoice_status(invoice_id)
            .await
            .map_err(CreditNoteError::from)?;
        Ok(())
    }
}
