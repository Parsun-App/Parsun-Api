use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[allow(async_fn_in_trait)]
pub trait SupplierPurchaseUsageQuery {
    async fn has_purchases(&self, supplier_id: Uuid) -> Result<bool, PurchaseError>;
    async fn find_supplier_ids_with_purchases(&self, supplier_ids: &[Uuid]) -> Result<Vec<Uuid>, PurchaseError>;
}
