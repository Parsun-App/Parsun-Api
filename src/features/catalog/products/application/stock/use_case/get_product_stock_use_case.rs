use uuid::Uuid;

use crate::features::catalog::products::application::stock::response::product_stock_by_warehouse_response::ProductStockByWarehouseResponse;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;

pub struct GetProductStockUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> GetProductStockUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        product_id: Uuid,
    ) -> Result<Vec<ProductStockByWarehouseResponse>, ProductError> {
        self.repository
            .find_by_id(product_id)
            .await?
            .ok_or(ProductError::NotFound(product_id))?;
        let stocks = self.repository.find_stock_by_product_id(product_id).await?;
        Ok(stocks
            .into_iter()
            .map(ProductStockByWarehouseResponse::from)
            .collect())
    }
}
