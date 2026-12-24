use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::invoices::application::cancel::request::cancel_invoice_request::CancelInvoiceRequest;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::invoices::domain::{
    exceptions::InvoiceError, repository::invoice_repository::InvoiceRepository,
};
use crate::features::sales::shared::stock_allocations::{invoice_allocations, invoice_remaining_allocations};

pub struct CancelInvoiceUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> CancelInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: CancelInvoiceRequest,
    ) -> Result<InvoiceDetailResponse, InvoiceError> {
        let mut invoice = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(InvoiceError::NotFound(id))?;
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| InvoiceError::Validation("Cancellation reason is required".into()))?;
        let has_active_payments: bool = db::query!(
            "SELECT EXISTS(
                SELECT 1 FROM payment_allocations pa
                JOIN payments p ON p.id = pa.payment_id
                WHERE pa.invoice_id = {id} AND p.status NOT IN ('CANCELLED', 'REJECTED')
            )"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        let has_notes: bool = db::query!(
            "SELECT EXISTS(SELECT 1 FROM credit_notes WHERE invoice_id = {id})
                OR EXISTS(SELECT 1 FROM debit_notes WHERE invoice_id = {id})"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        if has_active_payments || has_notes {
            return Err(InvoiceError::InvalidState(format!(
                "Invoice {} cannot be cancelled because it has active payments or notes",
                invoice.invoice_number()
            )));
        }
        let was_draft = invoice.status() == "DRAFT";
        let allocations = if was_draft {
            invoice_allocations(&invoice)
        } else {
            invoice_remaining_allocations(invoice.id()).await?
        };
        invoice.cancel(&reason)?;
        if was_draft {
            SalesStockService::release(&allocations).await?;
        } else {
            SalesStockService::restore(
                &allocations,
                "CANCEL_ENTRY",
                "INVOICE",
                invoice.id(),
                invoice.invoice_number(),
                "Factura cancelada",
            )
            .await?;
        }
        let saved = self.repository.save(&invoice).await?;
        NotificationService::notify_customer(
            saved.customer_id(),
            "INVOICE_CANCELLED",
            "INVOICE",
            saved.id(),
            vec![saved.invoice_number().to_owned(), reason],
        )
        .await?;
        Ok(InvoiceMapper::to_detail_response(
            &saved,
            0.0,
            0.0,
            Vec::new(),
            Vec::new(),
        ))
    }
}
