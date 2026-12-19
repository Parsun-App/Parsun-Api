use crate::features::inventory::warehouses::stock::application::transfer::request::transfer_stock_item::TransferStockItem;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct TransferStockRequest {
    pub destination_warehouse_id: Option<String>,
    pub items: Option<Vec<TransferStockItem>>,
    pub notes: Option<String>,
}
