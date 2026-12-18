use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::application::mappers::payment_method_mapper::PaymentMethodMapper;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct TogglePaymentMethodUseCase;

impl TogglePaymentMethodUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: uuid::Uuid) -> FinanceResult<PaymentMethodResponse> {
        self.execute_with_actor(id, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: uuid::Uuid,
        actor_id: Option<uuid::Uuid>,
    ) -> FinanceResult<PaymentMethodResponse> {
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle(actor_id)
                .await
                .map_err(|error| FinanceError::Forbidden(error.to_string()))?;
        }
        let repository = PaymentMethodRepositoryAdapter::new();
        let mut payment_method = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::NotFound(format!("Payment method not found: {id}")))?;
        payment_method.toggle_active();
        let saved = repository.save(&payment_method).await?;
        let has_records = repository.has_associated_records(saved.id.value()).await?;
        Ok(PaymentMethodMapper::to_response(&saved, has_records))
    }
}
