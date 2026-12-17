use laravel::numeric::Decimal;
use serde::Serialize;

use crate::features::catalog::products::application::dto::decimal_serde;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductDetailResponse {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: String,
    pub category_name: String,
    pub composite: bool,
    pub active: bool,
    pub deletable: bool,
    pub photo: Option<String>,
    #[serde(serialize_with = "decimal_serde::serialize_option_decimal")]
    pub purchase_price: Option<Decimal>,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub components: Vec<ComponentResponse>,
    pub product_prices: Vec<crate::features::catalog::products::application::dto::response::ProductPriceDetailResponse>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentResponse {
    pub id: String,
    pub component_product_id: String,
    pub component_product_code: String,
    pub component_product_name: String,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub quantity: Decimal,
}
