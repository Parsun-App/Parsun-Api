use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use crate::features::finance::treasury::shared::error::FinanceResult;

#[allow(async_fn_in_trait)]
pub trait PaymentRepository {
    async fn save(&self, payment: &Payment) -> FinanceResult<Payment>;
    async fn find_by_id(&self, id: Uuid) -> FinanceResult<Option<Payment>>;
    async fn delete_by_id(&self, id: Uuid) -> FinanceResult<()>;
    async fn count_by_payment_method(&self, id: Uuid) -> FinanceResult<i64>;
}
