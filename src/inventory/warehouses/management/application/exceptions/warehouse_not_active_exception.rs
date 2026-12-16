use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Warehouse is not active: {0}")]
pub struct WarehouseNotActiveException(pub Uuid);
