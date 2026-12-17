use serde::Serialize;

use crate::features::inventory::warehouses::stock::application::movements::response::stock_movement_response::StockMovementResponse;
use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockMovementGroup {
    pub id: String,
    pub name: String,
    pub movement_type: Option<MovementType>,
    pub product_code: Option<String>,
    pub category_name: Option<String>,
    pub warehouse_name: Option<String>,
    pub movement_count: i64,
    pub entry_quantity: f64,
    pub exit_quantity: f64,
    pub net_quantity: f64,
    pub items: Vec<StockMovementResponse>,
}
