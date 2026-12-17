use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Debug, Clone)]
pub struct ProductEntry {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseProductGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ProductEntry>, PurchaseError>;
}
