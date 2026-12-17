use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#in::stock_catalog_entry::StockCatalogEntry;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::shared::dto::PageResponse;

#[allow(async_fn_in_trait)]
pub trait StockCatalogQuery {
    async fn find_all_by_ids(&self, ids: &HashSet<Uuid>) -> Result<Vec<StockCatalogEntry>, ProductError>;
    async fn find_available_for_warehouses(
        &self,
        warehouse_ids: &HashSet<Uuid>,
    ) -> Result<PageResponse<StockCatalogEntry>, ProductError>;
}
