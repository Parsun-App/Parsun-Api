use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_payment_response::SupplierPaymentResponse;
use crate::features::finance::treasury::payments::payable::application::mappers::supplier_payment_mapper::SupplierPaymentMapper;
use crate::features::finance::treasury::payments::payable::infrastructure::persistence::adapters::supplier_payment_repository_adapter::SupplierPaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::utils::current_timestamp;

pub struct RejectSupplierPaymentUseCase;

impl RejectSupplierPaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        id: Uuid,
        reason: String,
        actor_id: Option<Uuid>,
        actor_name: &str,
    ) -> FinanceResult<SupplierPaymentResponse> {
        let repository = SupplierPaymentRepositoryAdapter::new();
        let mut payment = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Supplier payment not found: {id}")))?;
        let user_id = actor_id.unwrap_or_else(Uuid::nil);
        let now = current_timestamp().await?;
        payment.reject(&reason, user_id, actor_name, now)?;
        let saved = repository.save(&payment).await?;
        Ok(SupplierPaymentMapper::to_response(&saved))
    }
}
