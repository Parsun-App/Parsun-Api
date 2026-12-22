use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_response::PaymentResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;

pub struct GetPaymentByIdUseCase;

impl GetPaymentByIdUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: Uuid) -> FinanceResult<PaymentResponse> {
        let payment = PaymentRepositoryAdapter::new()
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Payment not found: {id}")))?;
        let repository = PaymentRepositoryAdapter::new();
        let splits = repository.find_splits(payment.id).await?;
        Ok(PaymentMapper::to_response_with_splits(&payment, &splits))
    }
}
