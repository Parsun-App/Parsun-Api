use uuid::Uuid;

use crate::features::finance::treasury::payment_methods::application::ports::inbound::payment_method_details_query::{
    PaymentMethodDetails, PaymentMethodDetailsQuery,
};
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[derive(Clone, Default)]
pub struct RepositoryPaymentMethodDetailsQuery;

impl PaymentMethodDetailsQuery for RepositoryPaymentMethodDetailsQuery {
    async fn find_by_id(&self, payment_method_id: Uuid) -> FinanceResult<Option<PaymentMethodDetails>> {
        Ok(PaymentMethodRepositoryAdapter::new()
            .find_by_id(payment_method_id)
            .await?
            .map(|method| PaymentMethodDetails {
                id: method.id.value(),
                name: method.name,
            }))
    }

    async fn find_by_code(&self, code: &str) -> FinanceResult<Option<PaymentMethodDetails>> {
        Ok(PaymentMethodRepositoryAdapter::new()
            .find_by_code(code)
            .await?
            .map(|method| PaymentMethodDetails {
                id: method.id.value(),
                name: method.name,
            }))
    }
}
