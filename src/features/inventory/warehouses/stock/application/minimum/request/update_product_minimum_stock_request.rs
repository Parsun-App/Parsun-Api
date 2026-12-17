use crate::features::inventory::warehouses::stock::application::minimum::request::warehouse_minimum_stock_item::WarehouseMinimumStockItem;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductMinimumStockRequest {
    pub items: Option<Vec<WarehouseMinimumStockItem>>,
}
