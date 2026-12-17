use std::collections::HashSet;

use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait ProductPriceTypeExistenceGateway {
    async fn existing_ids(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError>;
}
