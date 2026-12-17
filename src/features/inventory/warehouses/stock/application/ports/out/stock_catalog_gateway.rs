use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;

#[derive(Debug, Clone)]
pub struct CatalogComponent {
    pub product_id: Uuid,
    pub quantity: Decimal,
}

#[derive(Debug, Clone)]
pub struct CatalogProduct {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub composite: bool,
    pub components: Vec<CatalogComponent>,
}

#[allow(async_fn_in_trait)]
pub trait StockCatalogGateway {
    async fn get_product(&self, product_id: Uuid) -> Result<CatalogProduct, StockError>;
    async fn find_product(&self, product_id: Uuid) -> Result<Option<CatalogProduct>, StockError>;
}
