use std::collections::HashSet;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_stock_filter_gateway::ProductStockFilterGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalProductStockFilterGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalProductStockFilterGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductStockFilterGateway for LocalProductStockFilterGatewayAdapter {
    async fn available_product_ids(
        &self,
        warehouse_ids: &HashSet<Uuid>,
    ) -> Result<HashSet<Uuid>, ProductError> {
        self.repository.available_product_ids(warehouse_ids).await
    }
}
