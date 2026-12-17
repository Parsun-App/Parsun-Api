use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Product {product_id} has no stock record in warehouse {warehouse_id}")]
pub struct ProductNotInWarehouseException {
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
}
