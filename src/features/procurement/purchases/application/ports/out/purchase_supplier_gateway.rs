use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Debug, Clone)]
pub struct SupplierEntry {
    pub id: Uuid,
    pub name: String,
    pub rif: String,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseSupplierGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<SupplierEntry>, PurchaseError>;
    async fn credit_days(&self, id: Uuid) -> Result<i32, PurchaseError>;
    async fn find_by_ids(&self, ids: &[Uuid]) -> Result<Vec<SupplierEntry>, PurchaseError>;
}
