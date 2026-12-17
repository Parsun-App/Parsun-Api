use laravel::numeric::Decimal;
use serde::Serialize;

use crate::features::catalog::products::application::dto::decimal_serde;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductPriceDetailResponse {
    pub id: String,
    pub price_type_id: String,
    pub price_type_name: String,
    #[serde(serialize_with = "decimal_serde::serialize_decimal")]
    pub price: Decimal,
    #[serde(serialize_with = "decimal_serde::serialize_option_decimal")]
    pub profit_margin: Option<Decimal>,
}
