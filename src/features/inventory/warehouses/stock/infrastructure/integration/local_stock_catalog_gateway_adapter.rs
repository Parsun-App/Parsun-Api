use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
use crate::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::{
    CatalogComponent, CatalogProduct, StockCatalogGateway,
};

#[derive(Debug, db::FromRow)]
struct ProductRow {
    id: Uuid,
    code: String,
    name: String,
    composite: bool,
}

#[derive(Debug, db::FromRow)]
struct ComponentRow {
    product_id: Uuid,
    quantity: Decimal,
}

#[derive(Clone, Default)]
pub struct LocalStockCatalogGatewayAdapter;

impl LocalStockCatalogGatewayAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl StockCatalogGateway for LocalStockCatalogGatewayAdapter {
    async fn get_product(&self, product_id: Uuid) -> Result<CatalogProduct, StockError> {
        self.find_product(product_id)
            .await?
            .ok_or(StockError::ProductNotFound(product_id))
    }

    async fn find_product(&self, product_id: Uuid) -> Result<Option<CatalogProduct>, StockError> {
        let row: Option<ProductRow> =
            db::query!("SELECT id, code, name, composite FROM products WHERE id = {product_id}")
                .select_one_as()
                .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let components: Vec<ComponentRow> = db::query!(
            "SELECT component_product_id AS product_id, quantity
             FROM product_components WHERE parent_product_id = {product_id}"
        )
        .select_as()
        .await?;
        Ok(Some(CatalogProduct {
            id: row.id,
            code: row.code,
            name: row.name,
            composite: row.composite,
            components: components
                .into_iter()
                .map(|component| CatalogComponent {
                    product_id: component.product_id,
                    quantity: component.quantity,
                })
                .collect(),
        }))
    }
}
