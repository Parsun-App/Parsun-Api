#[derive(Debug, thiserror::Error)]
#[error("Warehouse with code already exists: {0}")]
pub struct DuplicateWarehouseCodeException(pub String);
