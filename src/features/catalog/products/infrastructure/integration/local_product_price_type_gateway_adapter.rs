use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_category_gateway::Entry;
use crate::features::catalog::products::application::ports::r#out::product_price_type_gateway::ProductPriceTypeGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalProductPriceTypeGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalProductPriceTypeGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductPriceTypeGateway for LocalProductPriceTypeGatewayAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Entry>, ProductError> {
        Ok(self
            .repository
            .price_type_name(id)
            .await?
            .map(|name| Entry { id, name }))
    }

    async fn require(&self, id: Uuid) -> Result<Entry, ProductError> {
        self.repository.require_price_type(id).await?;
        let name = self.repository.price_type_name(id).await?.unwrap_or_default();
        Ok(Entry { id, name })
    }
}
