use uuid::Uuid;

use crate::catalog::products::domain::exceptions::ProductError;
use crate::catalog::products::domain::repository::StockRecord;

#[allow(async_fn_in_trait)]
pub trait ProductWarehouseStockGateway {
    async fn findByProductId(&self, product_id: Uuid) -> Result<Vec<StockRecord>, ProductError>;
}
