use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;

#[allow(async_fn_in_trait)]
pub trait PaymentAllocationRepository {
    async fn save(&self, allocation: &PaymentAllocation) -> FinanceResult<()>;
}
