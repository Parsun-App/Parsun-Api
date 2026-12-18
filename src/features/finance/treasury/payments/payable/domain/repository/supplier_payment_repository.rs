use uuid::Uuid;

use crate::features::finance::treasury::payments::payable::domain::entity::supplier_payment::SupplierPayment;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[allow(async_fn_in_trait)]
pub trait SupplierPaymentRepository {
    async fn save(&self, payment: &SupplierPayment) -> FinanceResult<SupplierPayment>;
    async fn find_by_id(&self, id: Uuid) -> FinanceResult<Option<SupplierPayment>>;
    async fn delete_by_id(&self, id: Uuid) -> FinanceResult<()>;
}
