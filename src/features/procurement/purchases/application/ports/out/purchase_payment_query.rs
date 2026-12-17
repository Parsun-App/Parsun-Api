use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[allow(async_fn_in_trait)]
pub trait PurchasePaymentQuery {
    async fn find_paid_amount(&self, purchase_id: Uuid) -> Result<f64, PurchaseError>;
}
