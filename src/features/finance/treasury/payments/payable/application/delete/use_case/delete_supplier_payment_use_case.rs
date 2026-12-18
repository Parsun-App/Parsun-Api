use uuid::Uuid;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_status::SupplierPaymentStatus;
use crate::features::finance::treasury::payments::payable::infrastructure::persistence::adapters::supplier_payment_repository_adapter::SupplierPaymentRepositoryAdapter;

pub struct DeleteSupplierPaymentUseCase;

impl DeleteSupplierPaymentUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: Uuid) -> FinanceResult<()> {
        let repository = SupplierPaymentRepositoryAdapter::new();
        let payment = repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| FinanceError::Validation(format!("Supplier payment not found: {id}")))?;
        if payment.status == SupplierPaymentStatus::Applied {
            return Err(FinanceError::Conflict(
                "Cannot delete an applied supplier payment".into(),
            ));
        }
        repository.delete_by_id(id).await?;
        Ok(())
    }
}
