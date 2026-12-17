use std::collections::HashSet;

use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait ProductReferenceGateway {
    async fn find_referenced_product_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError>;
}
