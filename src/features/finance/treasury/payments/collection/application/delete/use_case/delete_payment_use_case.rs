use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;

pub struct DeletePaymentUseCase;

impl DeletePaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: Uuid) -> FinanceResult<()> {
        let repository = PaymentRepositoryAdapter::new();
        if repository.find_by_id(id).await?.is_none() {
            return Err(FinanceError::Validation(format!("Payment not found: {id}")));
        }
        repository.delete_by_id(id).await?;
        Ok(())
    }
}
