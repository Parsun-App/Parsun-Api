use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::application::ports::r#out::product_category_gateway::Entry;

#[allow(async_fn_in_trait)]
pub trait ProductPriceTypeGateway {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Entry>, ProductError>;
    async fn require(&self, id: Uuid) -> Result<Entry, ProductError>;
}
