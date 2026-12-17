use serde::Serialize;

use crate::features::inventory::warehouses::stock::application::dto::response::stock_overview_item::StockOverviewItem;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockOverviewGroup {
    pub id: String,
    pub name: String,
    pub product_code: Option<String>,
    pub category_name: Option<String>,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
    pub product_count: i64,
    pub warehouse_count: i64,
    pub items: Vec<StockOverviewItem>,
}
