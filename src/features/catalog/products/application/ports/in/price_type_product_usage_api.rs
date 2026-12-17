use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait PriceTypeProductUsageApi {
    async fn is_in_use_by_products(&self, price_type_id: Uuid) -> Result<bool, ProductError>;
    async fn find_ids_in_use_by_products(
        &self,
        price_type_ids: &HashSet<Uuid>,
    ) -> Result<HashSet<Uuid>, ProductError>;
}
