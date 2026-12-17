use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::invoices::domain::{
    exceptions::InvoiceError, repository::invoice_repository::InvoiceRepository,
};

pub struct DeleteInvoiceUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> DeleteInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), InvoiceError> {
        let invoice = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(InvoiceError::NotFound(id))?;
        invoice.ensure_deletable()?;
        if let Some(order_id) = invoice.order_id() {
            db::query!(
                "UPDATE orders SET status = 'CONFIRMED', invoice_id = NULL, invoice_number = NULL,
                        updated_at = CURRENT_TIMESTAMP
                 WHERE id = {order_id} AND status = 'INVOICED'"
            )
            .update()
            .await?;
        }
        self.repository.delete_by_id(id).await
    }
}
