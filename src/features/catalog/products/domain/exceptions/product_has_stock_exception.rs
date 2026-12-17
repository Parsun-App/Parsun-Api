use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Product with id {0} cannot be deleted because it has active stock in warehouses")]
pub struct ProductHasStockException(pub Uuid);
