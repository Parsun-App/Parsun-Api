use crate::features::inventory::warehouses::stock::application::adjustment::request::stock_adjustment_item::StockAdjustmentItem;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct StockAdjustmentRequest {
    pub items: Option<Vec<StockAdjustmentItem>>,
    pub notes: Option<String>,
}
