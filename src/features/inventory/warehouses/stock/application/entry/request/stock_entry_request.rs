use crate::features::inventory::warehouses::stock::application::dto::response::stock_batch_item::StockBatchItem;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct StockEntryRequest {
    pub items: Option<Vec<StockBatchItem>>,
}
