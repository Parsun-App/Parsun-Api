use uuid::Uuid;

use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;

#[derive(Debug, Clone)]
pub struct PurchaseLabels {
    pub number: String,
    pub supplier_name: String,
    pub supplier_rif: String,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseReturnProjectionQueryGateway {
    async fn find_purchase(&self, purchase_id: Uuid) -> Result<Option<PurchaseLabels>, PurchaseReturnError>;
    async fn find_warehouse_name(&self, warehouse_id: Uuid) -> Result<Option<String>, PurchaseReturnError>;
}
