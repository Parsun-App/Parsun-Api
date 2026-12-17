use std::collections::HashSet;

use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[allow(async_fn_in_trait)]
pub trait CustomerProductContextGateway {
    async fn require_price_type(&self, customer_ids: &[Uuid]) -> Result<Option<Uuid>, ProductError>;
    async fn accessible_warehouse_ids(
        &self,
        customer_id: Uuid,
    ) -> Result<HashSet<Uuid>, ProductError>;
}
