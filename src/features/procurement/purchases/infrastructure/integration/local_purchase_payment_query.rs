use laravel::db;
use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Clone, Default)]
pub struct LocalPurchasePaymentQuery;

impl LocalPurchasePaymentQuery {
    pub fn new() -> Self {
        Self
    }
}

impl PurchasePaymentQuery for LocalPurchasePaymentQuery {
    async fn find_paid_amount(&self, purchase_id: Uuid) -> Result<f64, PurchaseError> {
        let value: Option<f64> = db::query!(
            "SELECT COALESCE(SUM(allocated_amount), 0)::double precision AS amount
             FROM supplier_payment_allocations WHERE purchase_id = {purchase_id}"
        )
        .scalar::<f64>()
        .await?;
        Ok(value.unwrap_or(0.0))
    }
}
