use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#in::sales_product_catalog_entry::SalesProductCatalogEntry;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::shared::dto::PageResponse;

#[allow(async_fn_in_trait)]
pub trait SalesProductCatalogQuery {
    async fn find_product_ids_by_current_category(&self, category_id: Uuid) -> Result<HashSet<Uuid>, ProductError>;
    async fn find_for_transaction(
        &self,
        customer_id: Uuid,
        search: Option<String>,
        category_id: Option<Uuid>,
        composite: Option<bool>,
        with_stock: Option<bool>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<SalesProductCatalogEntry>, ProductError>;
}
