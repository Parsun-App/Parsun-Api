use laravel::numeric::Decimal;
use serde::Serialize;

use crate::features::catalog::products::application::dto::decimal_serde;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductListResponse {
    pub id: String,
    pub code: String,
    pub name: String,
    pub category_id: String,
    pub category_name: String,
    pub composite: bool,
    pub active: bool,
    #[serde(serialize_with = "decimal_serde::serialize_option_decimal")]
    pub purchase_price: Option<Decimal>,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub product_prices: Vec<ProductPriceListItem>,
    pub deletable: bool,
    pub low_stock: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductPriceListItem {
    pub price_type_id: String,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub price: Decimal,
}
