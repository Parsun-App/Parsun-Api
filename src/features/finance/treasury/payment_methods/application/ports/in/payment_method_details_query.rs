use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;

#[derive(Debug, Clone)]
pub struct PaymentMethodDetails {
    pub id: Uuid,
    pub name: String,
}

#[allow(async_fn_in_trait)]
pub trait PaymentMethodDetailsQuery {
    async fn find_by_id(&self, payment_method_id: Uuid) -> FinanceResult<Option<PaymentMethodDetails>>;
    async fn find_by_code(&self, code: &str) -> FinanceResult<Option<PaymentMethodDetails>>;
}
