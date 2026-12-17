use uuid::Uuid;

use crate::features::portal::application::dto::response::PaymentListResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;
use crate::features::portal::application::domain::repository::*;

pub struct GetPendingPortalPaymentsUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GetPendingPortalPaymentsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, invoice_id: Option<Uuid>) -> Result<Vec<PaymentListResponse>, PortalError> {
        let payments = self
            .repository
            .list_pending_payments(customer_id, invoice_id)
            .await?;
        Ok(payments
            .iter()
            .map(PaymentResponseMapper::to_list_response)
            .collect())
    }
}
