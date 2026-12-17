use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_low_stock_gateway::ProductLowStockGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalProductLowStockGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalProductLowStockGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductLowStockGateway for LocalProductLowStockGatewayAdapter {
    async fn all_low_stock_product_ids(&self) -> Result<HashSet<Uuid>, ProductError> {
        self.repository.find_low_stock_product_ids().await
    }

    async fn low_stock_product_ids(
        &self,
        product_ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError> {
        self.repository.find_low_stock_ids_for_products(product_ids).await
    }
}
