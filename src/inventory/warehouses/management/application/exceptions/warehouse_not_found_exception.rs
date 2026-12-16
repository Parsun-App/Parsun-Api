use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Warehouse not found with id: {0}")]
pub struct WarehouseNotFoundException(pub Uuid);
