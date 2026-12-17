use std::collections::HashSet;

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::application::transactions::response::product_with_stock_response::{ProductWithStockResponse, WarehouseStockItem};
use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::{ProductOrderFilters, ProductRepository};
use crate::shared::dto::PageResponse;

pub struct GetProductsForTransactionUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> GetProductsForTransactionUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_single(
        &self,
        customer_id: Uuid,
        search: Option<String>,
        category_id: Option<Uuid>,
        composite: Option<bool>,
        with_stock: Option<bool>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<ProductWithStockResponse>, ProductError> {
        self.execute(
            vec![customer_id],
            search,
            category_id,
            composite,
            with_stock,
            page,
            size,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn execute(
        &self,
        customer_ids: Vec<Uuid>,
        search: Option<String>,
        category_id: Option<Uuid>,
        composite: Option<bool>,
        with_stock: Option<bool>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<ProductWithStockResponse>, ProductError> {
        if customer_ids.is_empty() {
            return Err(ProductError::CustomerNotFound(
                "Debe indicar al menos un cliente".into(),
            ));
        }
        let price_type_id = self
            .repository
            .find_customer_price_type(customer_ids[0])
            .await?;
        let mut allowed_warehouse_ids = HashSet::new();
        for customer_id in &customer_ids {
            allowed_warehouse_ids.extend(
                self.repository
                    .accessible_warehouse_ids(*customer_id)
                    .await?,
            );
        }
        let page = page.max(0);
        let size = match size {
            value if value > 0 => value.min(1000),
            _ => 20,
        };
        let with_stock = with_stock.unwrap_or(true);
        let available_ids = self
            .repository
            .available_product_ids(&allowed_warehouse_ids)
            .await?;
        let product_ids_filter = if with_stock {
            Some((available_ids.clone(), true))
        } else if available_ids.is_empty() {
            None
        } else {
            Some((available_ids, false))
        };
        let search = search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let (rows, total) = self
            .repository
            .list_for_order(ProductOrderFilters {
                search,
                category_id,
                composite,
                product_ids_filter,
                page,
                size,
            })
            .await?;
        let mut content = Vec::new();
        for row in rows {
            let product = row.product;
            let category_name = row.category_name;
            let customer_price = self.resolve_customer_price(&product, price_type_id);
            let stocks = self
                .repository
                .find_stock_by_product_id(product.id())
                .await?;
            let stock_items = stocks
                .into_iter()
                .filter(|stock| {
                    stock.warehouse_exists
                        && allowed_warehouse_ids.contains(&stock.warehouse_id)
                })
                .map(|stock| WarehouseStockItem {
                    warehouse_id: stock.warehouse_id.to_string(),
                    warehouse_code: stock.warehouse_code,
                    warehouse_name: stock.warehouse_name,
                    quantity: stock.quantity,
                    reserved: stock.reserved,
                    available: stock.available,
                })
                .collect::<Vec<_>>();
            let total_stock = stock_items
                .iter()
                .fold(Decimal::from(0), |acc, item| acc + item.quantity.clone());
            content.push(ProductWithStockResponse {
                id: product.id().to_string(),
                code: product.code().to_owned(),
                name: product.name().to_owned(),
                category_id: product.category_id().to_string(),
                category_name,
                composite: product.composite(),
                active: product.active(),
                photo: product.photo().map(str::to_owned),
                customer_price,
                total_stock,
                base_unit: product.base_unit().to_owned(),
                sell_by_lot: product.sell_by_lot(),
                lot_type: product.lot_type().map(str::to_owned),
                units_per_lot: product.units_per_lot(),
                stock: stock_items,
            });
        }
        Ok(PageResponse::new(content, total, size, page))
    }

    fn resolve_customer_price(
        &self,
        product: &Product,
        price_type_id: Option<Uuid>,
    ) -> Option<Decimal> {
        let Some(price_type_id) = price_type_id else {
            return product.purchase_price().cloned();
        };
        product
            .product_prices()
            .iter()
            .find(|price| price.price_type_id() == price_type_id)
            .map(|price| price.price().clone())
            .or_else(|| product.purchase_price().cloned())
    }
}
