use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::SalesStockService;
use crate::features::platform::auth::authentication::application::services::auth_service;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::invoices::application::confirm::request::confirm_invoice_request::ConfirmInvoiceRequest;
use crate::features::sales::shared::stock_allocations::invoice_allocations;
use crate::features::sales::invoices::application::dto::response::invoice_detail_response::InvoiceDetailResponse;
use crate::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::invoices::domain::{
    exceptions::InvoiceError, repository::invoice_repository::InvoiceRepository,
};

pub struct ConfirmInvoiceUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> ConfirmInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: ConfirmInvoiceRequest,
        authenticated_user_id: Uuid,
    ) -> Result<InvoiceDetailResponse, InvoiceError> {
        if let Some(password) = request
            .confirmation_password
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            auth_service::verify_password(authenticated_user_id, password)
                .await
                .map_err(|error| InvoiceError::Validation(error.to_string()))?;
        }
        let mut invoice = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(InvoiceError::NotFound(id))?;
        invoice.confirm()?;
        let allocations = invoice_allocations(&invoice);
        SalesStockService::consume(
            &allocations,
            "INVOICE",
            invoice.id(),
            invoice.invoice_number(),
            "Factura confirmada",
        )
        .await?;
        let saved = self.repository.save(&invoice).await?;
        NotificationService::notify_customer(
            saved.customer_id(),
            "INVOICE_CONFIRMED",
            "INVOICE",
            saved.id(),
            vec![saved.invoice_number().to_owned()],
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
