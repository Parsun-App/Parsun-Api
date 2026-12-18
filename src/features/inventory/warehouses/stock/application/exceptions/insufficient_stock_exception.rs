use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error(
    "Insufficient stock for product {product_id} in warehouse {warehouse_id}: available={available}, requested={requested}"
)]
pub struct InsufficientStockException {
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub available: Decimal,
    pub requested: Decimal,
}
