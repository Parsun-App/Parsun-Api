use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;

pub struct DeletePaymentMethodUseCase;

impl DeletePaymentMethodUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, id: uuid::Uuid) -> FinanceResult<()> {
        let repository = PaymentMethodRepositoryAdapter::new();
        if repository.find_by_id(id).await?.is_none() {
            return Err(FinanceError::NotFound(format!("Payment method not found: {id}")));
        }
        if repository.has_associated_records(id).await? {
            return Err(FinanceError::Conflict(
                "No se puede eliminar el método de pago porque tiene pagos o cierres de caja asociados.".into(),
            ));
        }
        repository.delete(id).await?;
        Ok(())
    }
}
