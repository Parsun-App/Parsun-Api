use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Debug, Clone)]
pub struct PurchaseStockCommand {
    pub purchase_id: Uuid,
    pub purchase_number: String,
    pub allocations: Vec<PurchaseStockAllocation>,
}

#[derive(Debug, Clone)]
pub struct PurchaseStockAllocation {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: f64,
}

#[allow(async_fn_in_trait)]
pub trait InventoryGateway {
    async fn receive(&self, command: &PurchaseStockCommand) -> Result<(), PurchaseError>;
    async fn reverse_receipt(&self, command: &PurchaseStockCommand) -> Result<(), PurchaseError>;
}
