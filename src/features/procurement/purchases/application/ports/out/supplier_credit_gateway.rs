use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[allow(async_fn_in_trait)]
pub trait SupplierCreditGateway {
    async fn is_credit_available(&self, supplier_id: Uuid, amount: f64) -> Result<bool, PurchaseError>;
    async fn get_available_credit(&self, supplier_id: Uuid) -> Result<f64, PurchaseError>;
    async fn get_total_debt(&self, supplier_id: Uuid) -> Result<f64, PurchaseError>;
    async fn has_overdue_purchases(&self, supplier_id: Uuid) -> Result<bool, PurchaseError>;
}
