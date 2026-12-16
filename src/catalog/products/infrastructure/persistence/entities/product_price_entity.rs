use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct ProductPriceEntity {
    pub id: Uuid,
    pub product_id: Uuid,
    pub price_type_id: Uuid,
    pub price: Decimal,
    pub profit_margin: Option<Decimal>,
}
