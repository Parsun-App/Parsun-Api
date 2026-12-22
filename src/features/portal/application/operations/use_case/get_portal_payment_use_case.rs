use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::response::PaymentResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct GetPortalPaymentUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GetPortalPaymentUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, id: Uuid) -> Result<PaymentResponse, PortalError> {
        let payment = self
            .repository
            .find_payment_by_id(id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Payment not found: {id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, payment.customer_id, "Payment")?;
        let splits = self.repository.find_payment_splits(payment.id).await?;
        Ok(PaymentResponseMapper::to_response_with_splits(&payment, &splits))
    }
}
