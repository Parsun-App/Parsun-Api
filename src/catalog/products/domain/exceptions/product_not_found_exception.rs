use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Product not found with id: {0}")]
pub struct ProductNotFoundException(pub Uuid);
