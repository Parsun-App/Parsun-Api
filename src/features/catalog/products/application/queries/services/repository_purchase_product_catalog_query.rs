use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#in::purchase_product_catalog_query::{
    PurchaseProductCatalogEntry, PurchaseProductCatalogQuery,
};
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;

pub struct RepositoryPurchaseProductCatalogQuery {
    repository: PostgresProductRepository,
}

impl RepositoryPurchaseProductCatalogQuery {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl PurchaseProductCatalogQuery for RepositoryPurchaseProductCatalogQuery {
    async fn find_product(
        &self,
        product_id: Uuid,
    ) -> Result<Option<PurchaseProductCatalogEntry>, ProductError> {
        let Some(product) = self.repository.find_by_id(product_id).await? else {
            return Ok(None);
        };
        let category_name = self
            .repository
            .category_name(product.category_id())
            .await?
            .unwrap_or_default();
        Ok(Some(PurchaseProductCatalogEntry {
            id: product.id(),
            code: product.code().to_owned(),
            name: product.name().to_owned(),
            category_id: product.category_id(),
            category_name,
            base_unit: product.base_unit().to_owned(),
            sell_by_lot: product.sell_by_lot(),
            lot_type: product.lot_type().map(str::to_owned),
            units_per_lot: product.units_per_lot(),
            purchase_price: product.purchase_price().cloned(),
        }))
    }
}
