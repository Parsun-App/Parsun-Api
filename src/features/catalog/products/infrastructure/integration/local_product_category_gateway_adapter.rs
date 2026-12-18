use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_category_gateway::{
    Entry, ProductCategoryGateway,
};
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalProductCategoryGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalProductCategoryGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductCategoryGateway for LocalProductCategoryGatewayAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Entry>, ProductError> {
        Ok(self.repository.category_name(id).await?.map(|name| Entry { id, name }))
    }

    async fn require(&self, id: Uuid) -> Result<Entry, ProductError> {
        let name = self.repository.require_category(id).await?;
        Ok(Entry { id, name })
    }
}
