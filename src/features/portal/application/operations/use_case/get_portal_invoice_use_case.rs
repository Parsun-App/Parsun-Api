use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::response::InvoiceDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::invoice_response_mapper::InvoiceResponseMapper;

pub struct GetPortalInvoiceUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GetPortalInvoiceUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, id: Uuid) -> Result<InvoiceDetailResponse, PortalError> {
        let invoice = self
            .repository
            .find_invoice_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Invoice not found with id: {id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, invoice.customer_id, "Invoice")?;
        Ok(InvoiceResponseMapper::to_detail_response(&invoice))
    }
}
