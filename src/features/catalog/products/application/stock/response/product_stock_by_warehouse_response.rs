use laravel::numeric::Decimal;
use serde::Serialize;

use crate::features::catalog::products::application::dto::decimal_serde;
use crate::features::catalog::products::domain::repository::StockRecord;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductStockByWarehouseResponse {
    pub warehouse_id: String,
    pub warehouse_name: String,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub quantity: Decimal,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub minimum_stock: Decimal,
    pub last_movement_at: Option<String>,
}

impl ProductStockByWarehouseResponse {
    pub fn from(stock: StockRecord) -> Self {
        Self {
            warehouse_id: stock.warehouse_id.to_string(),
            warehouse_name: stock.warehouse_name,
            quantity: stock.quantity,
            minimum_stock: stock.minimum_stock,
            last_movement_at: stock.last_movement_at,
        }
    }
}
