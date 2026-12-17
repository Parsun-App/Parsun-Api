use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#out::product_file_storage_gateway::ProductFileStorageGateway;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;

pub struct RemoveProductPhotoUseCase<R: ProductRepository, S: ProductFileStorageGateway> {
    repository: R,
    storage: S,
}

impl<R: ProductRepository, S: ProductFileStorageGateway> RemoveProductPhotoUseCase<R, S> {
    pub fn new(repository: R, storage: S) -> Self {
        Self { repository, storage }
    }

    pub async fn execute(&self, product_id: Uuid) -> Result<(), ProductError> {
        let mut product = self
            .repository
            .find_by_id(product_id)
            .await?
            .ok_or(ProductError::NotFound(product_id))?;
        if let Some(photo) = product.photo().map(str::to_owned) {
            let _ = self.storage.remove(&photo).await;
        }
        product.remove_photo();
        self.repository.update(&product).await?;
        Ok(())
    }
}
