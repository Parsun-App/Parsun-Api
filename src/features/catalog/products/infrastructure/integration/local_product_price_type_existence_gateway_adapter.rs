use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_price_type_existence_gateway::ProductPriceTypeExistenceGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalProductPriceTypeExistenceGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalProductPriceTypeExistenceGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductPriceTypeExistenceGateway for LocalProductPriceTypeExistenceGatewayAdapter {
    async fn existing_ids(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError> {
        self.repository.existing_price_type_ids(ids).await
    }
}
