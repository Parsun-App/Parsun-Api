use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::sales::invoices::domain::{
    exceptions::InvoiceError, repository::invoice_repository::InvoiceRepository,
};
use crate::features::sales::shared::stock_allocations::invoice_allocations;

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
        let allocations = invoice_allocations(&invoice);
        SalesStockService::release(&allocations).await?;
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
