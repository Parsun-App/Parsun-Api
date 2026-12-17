use uuid::Uuid;

use crate::features::sales::invoices::credit_notes::application::create::use_case::create_credit_note_use_case::recalculate_invoice_status;
use crate::features::sales::invoices::credit_notes::domain::{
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

    pub async fn execute(&self, id: Uuid) -> Result<(), CreditNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| CreditNoteError::Validation(format!("Credit note not found: {id}")))?;
        let invoice_id = note.invoice_id();
        self.repository.delete(id).await?;
        recalculate_invoice_status(invoice_id).await?;
        Ok(())
    }
}
