use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::services::invoice_status_service::recalculate_invoice_status;
use crate::features::sales::invoices::domain::{
    exceptions::{DebitNoteError, status_label},
    repository::debit_note_repository::DebitNoteRepository,
    services::invoice_operation_policy,
};

pub struct DeleteDebitNoteUseCase<R: DebitNoteRepository> {
    repository: R,
}

impl<R: DebitNoteRepository> DeleteDebitNoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_global(&self, id: Uuid) -> Result<(), DebitNoteError> {
        let note = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(DebitNoteError::NotFound(id))?;
        self.execute(note.invoice_id(), id).await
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
        let invoice: Option<(String, String)> =
            db::query!("SELECT invoice_number, status FROM invoices WHERE id = {invoice_id}")
                .select_one_as()
                .await?;
        let Some((invoice_number, invoice_status)) = invoice else {
            return Err(DebitNoteError::NotFound(invoice_id));
        };
        if !invoice_operation_policy::allows_notes(&invoice_status) {
            return Err(DebitNoteError::InvalidState(format!(
                "Cannot delete debit note for invoice {invoice_number}. Current status: {}",
                status_label(&invoice_status)
            )));
        }
        self.repository.delete(id).await?;
        recalculate_invoice_status(invoice_id)
            .await
            .map_err(DebitNoteError::from)?;
        Ok(())
    }
}
