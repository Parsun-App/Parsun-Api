use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Warehouse {0} has active stock and cannot be deleted")]
pub struct WarehouseHasActiveStockException(pub Uuid);
