use std::collections::HashSet;

use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait ProductLowStockGateway {
    async fn all_low_stock_product_ids(&self) -> Result<HashSet<Uuid>, ProductError>;
    async fn low_stock_product_ids(
        &self,
        product_ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError>;
}
