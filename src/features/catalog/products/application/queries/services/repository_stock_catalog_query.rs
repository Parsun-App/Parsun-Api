use std::collections::HashSet;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#in::stock_catalog_entry::StockCatalogEntry;
use crate::features::catalog::products::application::ports::r#in::stock_catalog_query::StockCatalogQuery;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;
use crate::features::catalog::products::domain::repository::ProductOrderFilters;
use crate::shared::dto::PageResponse;

pub struct RepositoryStockCatalogQuery {
    repository: PostgresProductRepository,
}

impl RepositoryStockCatalogQuery {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl StockCatalogQuery for RepositoryStockCatalogQuery {
    async fn find_all_by_ids(&self, ids: &HashSet<Uuid>) -> Result<Vec<StockCatalogEntry>, ProductError> {
        let mut result = Vec::new();
        for id in ids {
            if let Some(product) = self.repository.find_by_id(*id).await? {
                let category_name = self
                    .repository
                    .category_name(product.category_id())
                    .await?
                    .unwrap_or_default();
                let stocks = self.repository.find_stock_by_product_id(*id).await?;
                let total = stocks
                    .iter()
                    .fold(Decimal::from(0), |acc, stock| acc + stock.quantity.clone());
                result.push(StockCatalogEntry {
                    id: product.id(),
                    code: product.code().to_owned(),
                    name: product.name().to_owned(),
                    category_id: product.category_id(),
                    category_name,
                    composite: product.composite(),
                    active: product.active(),
                    base_unit: product.base_unit().to_owned(),
                    sell_by_lot: product.sell_by_lot(),
                    lot_type: product.lot_type().map(str::to_owned),
                    units_per_lot: product.units_per_lot(),
                    total_stock: total,
                });
            }
        }
        Ok(result)
    }

    async fn find_available_for_warehouses(
        &self,
        warehouse_ids: &HashSet<Uuid>,
    ) -> Result<PageResponse<StockCatalogEntry>, ProductError> {
        let available = self.repository.available_product_ids(warehouse_ids).await?;
        let entries = self.find_all_by_ids(&available).await?;
        let total = entries.len() as i64;
        Ok(PageResponse::new(entries, total, total.max(1), 0))
    }
}
