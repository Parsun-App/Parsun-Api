use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Product with id {product_id} has associated records")]
pub struct ProductReferencedException {
    pub product_id: Uuid,
}

impl ProductReferencedException {
    pub fn new(product_id: Uuid) -> Self {
        Self { product_id }
    }
}
