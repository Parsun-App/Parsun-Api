use std::collections::HashSet;

use laravel::db;
use uuid::Uuid;

use crate::features::catalog::products::application::ports::r#in::sales_product_catalog_entry::{
    SalesProductCatalogEntry, Stock,
};
use crate::features::catalog::products::application::ports::r#in::sales_product_catalog_query::SalesProductCatalogQuery;
use crate::features::catalog::products::application::transactions::use_case::GetProductsForTransactionUseCase;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::infrastructure::persistence::adapters::PostgresProductRepository;
use crate::shared::dto::PageResponse;

#[derive(Debug, db::FromRow)]
struct IdRow {
    id: Uuid,
}

pub struct LocalSalesProductCatalogQuery {
    repository: PostgresProductRepository,
}

impl LocalSalesProductCatalogQuery {
    pub fn new(repository: PostgresProductRepository) -> Self {
        Self { repository }
    }
}

impl SalesProductCatalogQuery for LocalSalesProductCatalogQuery {
    async fn find_product_ids_by_current_category(
        &self,
        category_id: Uuid,
    ) -> Result<HashSet<Uuid>, ProductError> {
        let rows: Vec<IdRow> = db::query!(
            "SELECT id FROM products WHERE category_id = {category_id}"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn find_for_transaction(
        &self,
        customer_id: Uuid,
        search: Option<String>,
        category_id: Option<Uuid>,
        composite: Option<bool>,
        with_stock: Option<bool>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<SalesProductCatalogEntry>, ProductError> {
        let use_case =
            GetProductsForTransactionUseCase::new(PostgresProductRepository::new());
        let result = use_case
            .execute_single(
                customer_id,
                search,
                category_id,
                composite,
                with_stock,
                page,
                size,
            )
            .await?;
        let content = result
            .content
            .into_iter()
            .map(|item| SalesProductCatalogEntry {
                id: Uuid::parse_str(&item.id).unwrap_or_default(),
                code: item.code,
                name: item.name,
                category_id: Uuid::parse_str(&item.category_id).unwrap_or_default(),
                category_name: item.category_name,
                composite: item.composite,
                active: item.active,
                photo: item.photo,
                customer_price: item.customer_price,
                total_stock: item.total_stock,
                base_unit: item.base_unit,
                sell_by_lot: item.sell_by_lot,
                lot_type: item.lot_type,
                units_per_lot: item.units_per_lot,
                stock: item
                    .stock
                    .into_iter()
                    .map(|stock| Stock {
                        warehouse_id: Uuid::parse_str(&stock.warehouse_id).unwrap_or_default(),
                        warehouse_code: stock.warehouse_code,
                        warehouse_name: stock.warehouse_name,
                        quantity: stock.quantity,
                        reserved: stock.reserved,
                        available: stock.available,
                    })
                    .collect(),
            })
            .collect();
        let _ = &self.repository;
        Ok(PageResponse::new(
            content,
            result.total_elements,
            result.size,
            result.number,
        ))
    }
}
