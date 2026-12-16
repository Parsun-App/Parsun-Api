use uuid::Uuid;

use crate::catalog::products::application::ports::r#out::product_warehouse_stock_gateway::ProductWarehouseStockGateway;
use crate::catalog::products::domain::exceptions::ProductError;
use crate::catalog::products::domain::repository::{ProductRepository, StockRecord};
use crate::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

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
