use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::response::PaymentListResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;

pub struct GetPendingPortalPaymentsUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GetPendingPortalPaymentsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        invoice_id: Option<Uuid>,
    ) -> Result<Vec<PaymentListResponse>, PortalError> {
        let payments = self.repository.list_pending_payments(customer_id, invoice_id).await?;
        let mut response = Vec::with_capacity(payments.len());
        for payment in &payments {
            let splits = self.repository.find_payment_splits(payment.id).await?;
            response.push(PaymentResponseMapper::to_list_response_with_splits(payment, &splits));
        }
        Ok(response)
    }
}
