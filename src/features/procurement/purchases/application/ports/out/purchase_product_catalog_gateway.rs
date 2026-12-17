use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::shared::dto::PageResponse;

#[derive(Debug, Clone)]
pub struct ProductCatalogEntry {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub active: bool,
    pub purchase_price: Option<f64>,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
}

#[allow(async_fn_in_trait)]
pub trait PurchaseProductCatalogGateway {
    async fn find(
        &self,
        search: Option<&str>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<ProductCatalogEntry>, PurchaseError>;
}
