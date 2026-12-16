use uuid::Uuid;

use crate::catalog::products::application::ports::r#out::product_category_gateway::{Entry, ProductCategoryGateway};
use crate::catalog::products::domain::exceptions::ProductError;
use crate::catalog::products::domain::repository::ProductRepository;
use crate::catalog::products::infrastructure::persistence::adapters::JpaProductRepository;

pub struct LocalProductCategoryGatewayAdapter {
    repository: JpaProductRepository,
}

impl LocalProductCategoryGatewayAdapter {
    pub fn new(repository: JpaProductRepository) -> Self {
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
