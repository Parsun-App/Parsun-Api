use uuid::Uuid;

use crate::features::finance::treasury::payment_methods::application::ports::out::payment_method_usage_gateway::PaymentMethodUsageGateway;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[derive(Clone, Default)]
pub struct LocalPaymentMethodUsageGateway;

impl LocalPaymentMethodUsageGateway {
    pub fn new() -> Self {
        Self
    }
}

impl PaymentMethodUsageGateway for LocalPaymentMethodUsageGateway {
    async fn has_associated_records(&self, payment_method_id: Uuid) -> FinanceResult<bool> {
        PaymentMethodRepositoryAdapter::new()
            .has_associated_records(payment_method_id)
            .await
    }
}
