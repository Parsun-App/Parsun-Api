use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Debug, Clone)]
pub struct Warehouse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Stock {
    pub warehouse_id: Uuid,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
    pub minimum_stock: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PurchaseProcesses {
    pub manufacturing: f64,
    pub sent: f64,
    pub receiving: f64,
    pub confirmed: f64,
    pub returned: f64,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseWarehouseGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, PurchaseError>;
    async fn active_warehouses(&self) -> Result<Vec<Warehouse>, PurchaseError>;
    async fn find_by_product_id(&self, product_id: Uuid) -> Result<Vec<Stock>, PurchaseError>;
    async fn product_purchase_processes(
        &self,
        _product_id: Uuid,
    ) -> Result<PurchaseProcesses, PurchaseError> {
        Ok(PurchaseProcesses::default())
    }
}
