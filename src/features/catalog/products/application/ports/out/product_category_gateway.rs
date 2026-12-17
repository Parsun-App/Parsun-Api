use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: Uuid,
    pub name: String,
}

#[allow(async_fn_in_trait)]
pub trait ProductCategoryGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Entry>, ProductError>;
    async fn require(&self, id: Uuid) -> Result<Entry, ProductError>;
}
