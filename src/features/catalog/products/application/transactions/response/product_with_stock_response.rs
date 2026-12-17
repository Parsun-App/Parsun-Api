use laravel::numeric::Decimal;
use serde::Serialize;

use crate::features::catalog::products::application::dto::decimal_serde;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductWithStockResponse {
    pub id: String,
    pub code: String,
    pub name: String,
    pub category_id: String,
    pub category_name: String,
    pub composite: bool,
    pub active: bool,
    pub photo: Option<String>,
    #[serde(serialize_with = "decimal_serde::serialize_option_decimal")]
    pub customer_price: Option<Decimal>,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub total_stock: Decimal,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub stock: Vec<WarehouseStockItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WarehouseStockItem {
    pub warehouse_id: String,
    pub warehouse_code: Option<String>,
    pub warehouse_name: String,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub quantity: Decimal,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub reserved: Decimal,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub available: Decimal,
}
