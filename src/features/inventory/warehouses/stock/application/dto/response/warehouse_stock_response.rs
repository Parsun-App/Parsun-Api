use serde::Serialize;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseStockResponse {
    pub id: Uuid,
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub product_code: String,
    pub product_name: String,
    pub composite: bool,
    pub quantity: f64,
    pub minimum_stock: f64,
    pub last_movement_at: String,
    pub updated_at: String,
}

impl WarehouseStockResponse {
    pub fn from_stock(stock: &WarehouseStock, product_code: String, product_name: String, composite: bool) -> Self {
        Self {
            id: stock.id(),
            warehouse_id: stock.warehouse_id(),
            product_id: stock.product_id(),
            product_code,
            product_name,
            composite,
            quantity: stock.quantity().to_f64().unwrap_or(0.0),
            minimum_stock: stock.minimum_stock().to_f64().unwrap_or(0.0),
            last_movement_at: stock.last_movement_at().to_owned(),
            updated_at: stock.updated_at().to_owned(),
        }
    }
}
