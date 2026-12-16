use uuid::Uuid;

use crate::finance::treasury::shared::error::FinanceResult;
use crate::finance::treasury::payment_methods::application::ports::out::payment_method_usage_gateway::PaymentMethodUsageGateway;
use crate::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;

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
