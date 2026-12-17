use std::collections::HashMap;

use uuid::Uuid;

use crate::features::catalog::products::application::dto::response::ProductDetailResponse;
use crate::features::catalog::products::application::mappers::ProductMapper;
use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;

pub struct GetProductUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> GetProductUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<ProductDetailResponse, ProductError> {
        let product = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(ProductError::NotFound(id))?;
        let category_name = self
            .repository
            .category_name(product.category_id())
            .await?
            .unwrap_or_default();
        let mut component_products = HashMap::new();
        for component in product.components() {
            if let Some(target) = self
                .repository
                .find_by_id(component.component_product_id())
                .await?
            {
                component_products.insert(target.id(), target);
            }
        }
        let mut price_type_names = HashMap::new();
        for price in product.product_prices() {
            let name = self
                .repository
                .price_type_name(price.price_type_id())
                .await?
                .unwrap_or_default();
            price_type_names.insert(price.price_type_id(), name);
        }
        let references = self.repository.find_external_reference_ids(&[id]).await?;
        let deletable = !references.contains(&id);
        Ok(ProductMapper::to_detail_response(
            &product,
            &category_name,
            &component_products,
            &price_type_names,
            deletable,
        ))
    }
}
