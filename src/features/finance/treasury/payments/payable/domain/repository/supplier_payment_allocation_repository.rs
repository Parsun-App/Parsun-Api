use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment_allocation::SupplierPaymentAllocation;

#[allow(async_fn_in_trait)]
pub trait SupplierPaymentAllocationRepository {
    async fn save(&self, allocation: &SupplierPaymentAllocation) -> FinanceResult<()>;
    async fn allocated_amount_by_purchase_id(&self, purchase_id: Uuid) -> FinanceResult<Decimal>;
}
