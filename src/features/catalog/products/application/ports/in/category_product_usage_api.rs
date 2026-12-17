use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait CategoryProductUsageApi {
    async fn count_active_products_by_category(&self, category_id: Uuid) -> Result<i64, ProductError>;
    async fn count_active_products_by_category_ids(
        &self,
        ids: &HashSet<Uuid>,
    ) -> Result<Vec<(Uuid, i64)>, ProductError>;
}
