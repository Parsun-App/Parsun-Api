use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Debug, Clone)]
pub struct PurchaseProductCatalogEntry {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub purchase_price: Option<Decimal>,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseProductCatalogQuery {
    async fn find_product(&self, product_id: Uuid) -> Result<Option<PurchaseProductCatalogEntry>, ProductError>;
}
