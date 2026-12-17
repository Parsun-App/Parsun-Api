use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::application::mappers::payment_method_mapper::PaymentMethodMapper;
use crate::features::finance::treasury::payment_methods::application::update::request::update_payment_method_request::UpdatePaymentMethodRequest;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;

pub struct UpdatePaymentMethodUseCase;

impl UpdatePaymentMethodUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: uuid::Uuid, request: UpdatePaymentMethodRequest) -> FinanceResult<PaymentMethodResponse> {
        let repository = PaymentMethodRepositoryAdapter::new();
        let mut payment_method = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::NotFound(format!("Payment method not found: {id}")))?;
        let name = request.name.unwrap_or_default();
        payment_method.update(name, request.description, request.is_active)?;
        let saved = repository.save(&payment_method).await?;
        let has_records = repository.has_associated_records(saved.id.value()).await?;
        Ok(PaymentMethodMapper::to_response(&saved, has_records))
    }
}
