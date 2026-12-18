use uuid::Uuid;

use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::application::mappers::payment_method_mapper::PaymentMethodMapper;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

pub struct GetPaymentMethodByIdUseCase;

impl GetPaymentMethodByIdUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: Uuid) -> FinanceResult<PaymentMethodResponse> {
        let repository = PaymentMethodRepositoryAdapter::new();
        let payment_method = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::NotFound(format!("Payment method not found: {id}")))?;
        let has_associated_records = repository.has_associated_records(id).await?;
        Ok(PaymentMethodMapper::to_response(
            &payment_method,
            has_associated_records,
        ))
    }
}
