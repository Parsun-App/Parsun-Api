use std::collections::HashSet;

use uuid::Uuid;

use crate::features::catalog::products::application::dto::request::{ListLowStockQuery, ListProductsQuery};
use crate::features::catalog::products::application::dto::response::ProductListResponse;
use crate::features::catalog::products::application::mappers::ProductMapper;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::{ProductListFilters, ProductRepository};
use crate::shared::dto::PageResponse;

pub struct ListProductsUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> ListProductsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        query: ListProductsQuery,
    ) -> Result<PageResponse<ProductListResponse>, ProductError> {
        let search = normalize_search(query.search);
        let page = query.page.unwrap_or(0).max(0);
        let size = normalize_size(query.size, 10);
        let order_by = query.order_by.unwrap_or_else(|| "name".to_owned());
        let order_dir = query.order_dir.unwrap_or_else(|| "asc".to_owned());
        let action_delete = query.action.as_deref() == Some("DELETE");

        if action_delete {
            let (all, _total) = self
                .fetch(
                    search,
                    query.category_id,
                    query.active,
                    query.composite,
                    query.low_stock,
                    0,
                    i64::from(i32::MAX),
                    order_by,
                    order_dir,
                )
                .await?;
            let filtered = all
                .into_iter()
                .filter(|item| item.deletable)
                .collect::<Vec<_>>();
            let total = filtered.len() as i64;
            let start = (page * size).max(0) as usize;
            let content = filtered
                .into_iter()
                .skip(start)
                .take(size as usize)
                .collect::<Vec<_>>();
            return Ok(PageResponse::new(content, total, size, page));
        }

        let (content, total) = self
            .fetch(
                search,
                query.category_id,
                query.active,
                query.composite,
                query.low_stock,
                page,
                size,
                order_by,
                order_dir,
            )
            .await?;
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn execute_low_stock(
        &self,
        query: ListLowStockQuery,
    ) -> Result<PageResponse<ProductListResponse>, ProductError> {
        let page = query.page.unwrap_or(0).max(0);
        let size = normalize_size(query.size, 10);
        let order_by = query.order_by.unwrap_or_else(|| "name".to_owned());
        let order_dir = query.order_dir.unwrap_or_else(|| "asc".to_owned());
        let category_id = query.category_id;
        let (content, total) = self
            .fetch(
                normalize_search(query.search),
                category_id,
                query.active,
                query.composite,
                Some(true),
                page,
                size,
                order_by,
                order_dir,
            )
            .await?;
        Ok(PageResponse::new(content, total, size, page))
    }

    #[allow(clippy::too_many_arguments)]
    async fn fetch(
        &self,
        search: Option<String>,
        category_id: Option<Uuid>,
        active: Option<bool>,
        composite: Option<bool>,
        low_stock: Option<bool>,
        page: i64,
        size: i64,
        order_by: String,
        order_dir: String,
    ) -> Result<(Vec<ProductListResponse>, i64), ProductError> {
        let all_low_stock = if low_stock.is_some() {
            Some(self.repository.find_low_stock_product_ids().await?)
        } else {
            None
        };
        if low_stock == Some(true) {
            if all_low_stock.as_ref().is_some_and(HashSet::is_empty) {
                return Ok((Vec::new(), 0));
            }
        }
        let low_stock_ids = match (low_stock, all_low_stock) {
            (Some(true), Some(ids)) => Some((ids, true)),
            (Some(false), Some(ids)) if !ids.is_empty() => Some((ids, false)),
            _ => None,
        };
        let (rows, total) = self
            .repository
            .list_with_filters(ProductListFilters {
                search,
                category_id,
                active,
                composite,
                low_stock_ids,
                page,
                size,
                order_by,
                order_dir,
            })
            .await?;
        let product_ids = rows.iter().map(|row| row.product.id()).collect::<Vec<_>>();
        let references = self.repository.find_ids_with_references(&product_ids).await?;
        let low_stock_ids_for_page = if product_ids.is_empty() {
            HashSet::new()
        } else {
            self.repository
                .find_low_stock_ids_for_products(&product_ids)
                .await?
        };
        let content = rows
            .into_iter()
            .map(|row| {
                let deletable = !references.contains(&row.product.id());
                let low_stock_flag = low_stock_ids_for_page.contains(&row.product.id());
                ProductMapper::to_list_response(
                    &row.product,
                    &row.category_name,
                    deletable,
                    low_stock_flag,
                )
            })
            .collect();
        Ok((content, total))
    }
}

fn normalize_search(search: Option<String>) -> Option<String> {
    search
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn normalize_size(size: Option<i64>, default_size: i64) -> i64 {
    match size {
        Some(value) if value > 0 => value.min(1000),
        _ => default_size,
    }
}
