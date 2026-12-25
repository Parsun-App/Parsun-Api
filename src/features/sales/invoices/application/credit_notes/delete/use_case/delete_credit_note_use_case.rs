use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
    exceptions::{CreditNoteError, status_label},
    repository::credit_note_repository::CreditNoteRepository,
    services::invoice_operation_policy,
};

pub struct DeleteCreditNoteUseCase<R: CreditNoteRepository> {
    repository: R,
}

impl<R: CreditNoteRepository> DeleteCreditNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_global(&self, id: Uuid) -> Result<(), CreditNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(CreditNoteError::NotFound(id))?;
        self.execute(note.invoice_id(), id).await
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
        let invoice: Option<(String, String)> =
            db::query!("SELECT invoice_number, status FROM invoices WHERE id = {invoice_id}")
                .select_one_as()
                .await?;
        let Some((invoice_number, invoice_status)) = invoice else {
            return Err(CreditNoteError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_notes(&invoice_status) {
            return Err(CreditNoteError::InvalidState(format!(
                "Cannot delete credit note for invoice {invoice_number}. Current status: {}",
                status_label(&invoice_status)
            )));
        }
        self.repository.delete(id).await?;
        recalculate_invoice_status(invoice_id)
            .await
            .map_err(CreditNoteError::from)?;
        Ok(())
    }
}
