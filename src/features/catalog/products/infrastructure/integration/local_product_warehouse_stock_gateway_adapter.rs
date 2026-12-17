use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_warehouse_stock_gateway::ProductWarehouseStockGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::{ProductRepository, StockRecord};
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct LocalProductWarehouseStockGatewayAdapter {
    repository: PostgresProductRepository,
}

impl LocalProductWarehouseStockGatewayAdapter {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl ProductWarehouseStockGateway for LocalProductWarehouseStockGatewayAdapter {
    async fn findByProductId(&self, product_id: Uuid) -> Result<Vec<StockRecord>, ProductError> {
        self.repository.find_stock_by_product_id(product_id).await
    }
}
