use std::collections::HashMap;

use uuid::Uuid;

use crate::features::catalog::products::application::dto::response::ProductDetailResponse;
use crate::features::catalog::products::application::mappers::ProductMapper;
use crate::features::catalog::products::application::ports::r#out::product_file_storage_gateway::ProductFileStorageGateway;
use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;

pub struct UploadProductPhotoUseCase<R: ProductRepository, S: ProductFileStorageGateway> {
    repository: R,
    storage: S,
}

impl<R: ProductRepository, S: ProductFileStorageGateway> UploadProductPhotoUseCase<R, S> {
    pub fn new(repository: R, storage: S) -> Self {
        Self { repository, storage }
    }

    pub async fn execute(
        &self,
        product_id: Uuid,
        original_filename: &str,
        bytes: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<ProductDetailResponse, ProductError> {
        let mut product = self
            .repository
            .find_by_id(product_id)
            .await?
            .ok_or(ProductError::NotFound(product_id))?;
        if let Some(photo) = product.photo().map(str::to_owned) {
            let _ = self.storage.remove(&photo).await;
        }
        let stored = self
            .storage
            .store(
                &format!("products/{original_filename}"),
                bytes,
                content_type,
            )
            .await?;
        product.assign_photo(stored);
        let saved = self.repository.update(&product).await?;
        let category_name = self
            .repository
            .category_name(saved.category_id())
            .await?
            .unwrap_or_default();
        let mut component_products = HashMap::new();
        for component in saved.components() {
            if let Some(target) = self
                .repository
                .find_by_id(component.component_product_id())
                .await?
            {
                component_products.insert(target.id(), target);
            }
        }
        let mut price_type_names = HashMap::new();
        for price in saved.product_prices() {
            let name = self
                .repository
                .price_type_name(price.price_type_id())
                .await?
                .unwrap_or_default();
            price_type_names.insert(price.price_type_id(), name);
        }
        Ok(ProductMapper::to_detail_response(
            &saved,
            &category_name,
            &component_products,
            &price_type_names,
            true,
        ))
    }
}
