use std::collections::HashSet;

use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait ProductStockFilterGateway {
    async fn available_product_ids(
        &self,
        warehouse_ids: &HashSet<Uuid>,
    ) -> Result<HashSet<Uuid>, ProductError>;
}
