use laravel::numeric::Decimal;
use uuid::Uuid;

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct ProductPriceRequest {
    pub price_type_id: Option<Uuid>,
    pub price: Option<Decimal>,
    pub profit_margin: Option<Decimal>,
}
