use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;

#[allow(async_fn_in_trait)]
pub trait PaymentMethodUsageGateway {
    async fn has_associated_records(&self, payment_method_id: Uuid) -> FinanceResult<bool>;
}
