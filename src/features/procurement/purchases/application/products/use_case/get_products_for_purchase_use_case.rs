use std::collections::HashMap;
use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_product_response::{
    PurchaseProductResponse, WarehouseStockItem,
};
use crate::features::procurement::purchases::application::ports::out::purchase_product_catalog_gateway::PurchaseProductCatalogGateway;
use crate::features::procurement::purchases::application::ports::out::purchase_warehouse_gateway::{
    PurchaseWarehouseGateway, Stock, Warehouse,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::shared::dto::PageResponse;

pub struct GetProductsForPurchaseUseCase<CG, WG> {
    product_repository: CG,
    warehouse_repository: WG,
}

impl<CG, WG> GetProductsForPurchaseUseCase<CG, WG>
where
    CG: PurchaseProductCatalogGateway,
    WG: PurchaseWarehouseGateway,
{
    pub fn new(product_repository: CG, warehouse_repository: WG) -> Self {
        Self {
            product_repository,
            warehouse_repository,
        }
    }

    pub async fn execute(
        &self,
        search: Option<String>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<PageResponse<PurchaseProductResponse>, PurchaseError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size };
        let all_warehouses = self.warehouse_repository.active_warehouses().await?;
        let products_page = self
            .product_repository
            .find(search.as_deref(), category_id, page, size)
            .await?;

        let mut content = Vec::with_capacity(products_page.content.len());
        for product in &products_page.content {
            let stock_rows = self
                .warehouse_repository
                .find_by_product_id(product.id)
                .await?;
            let stock_by_warehouse: HashMap<Uuid, Stock> = stock_rows
                .into_iter()
                .map(|stock| (stock.warehouse_id, stock))
                .collect();
            let mut stock_items = Vec::with_capacity(all_warehouses.len());
            let mut total_stock = 0.0;
            for warehouse in &all_warehouses {
                let stock = stock_by_warehouse.get(&warehouse.id);
                let quantity = stock.map(|s| s.quantity).unwrap_or(0.0);
                let reserved = stock.map(|s| s.reserved).unwrap_or(0.0);
                let available = stock.map(|s| s.available).unwrap_or(0.0);
                total_stock += quantity;
                stock_items.push(WarehouseStockItem {
                    warehouse_id: warehouse.id.to_string(),
                    warehouse_code: warehouse.code.clone(),
                    warehouse_name: warehouse.name.clone(),
                    quantity,
                    reserved,
                    available,
                });
            }
            content.push(PurchaseProductResponse {
                id: product.id.to_string(),
                code: product.code.clone(),
                name: product.name.clone(),
                category_id: product.category_id.to_string(),
                category_name: product.category_name.clone(),
                active: product.active,
                base_unit: product.base_unit.clone(),
                sell_by_lot: product.sell_by_lot,
                lot_type: product.lot_type.clone(),
                units_per_lot: product.units_per_lot,
                stock: total_stock,
                stock_items,
                purchase_price: product.purchase_price,
            });
        }
        Ok(PageResponse::new(
            content,
            products_page.total_elements,
            products_page.size,
            products_page.number,
        ))
    }
}
