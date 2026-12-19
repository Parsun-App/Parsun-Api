use uuid::Uuid;

use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::invoices::application::cancel::request::cancel_invoice_request::CancelInvoiceRequest;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::invoices::domain::{
    exceptions::InvoiceError, repository::invoice_repository::InvoiceRepository,
};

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
        invoice.cancel(&reason)?;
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
