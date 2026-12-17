use uuid::Uuid;

use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;

pub struct DeleteProductUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> DeleteProductUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), ProductError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or(ProductError::NotFound(id))?;
        self.repository
            .delete_component_references_by_product_id(id)
            .await?;
        self.repository.delete(id).await?;
        Ok(())
    }
}
