pub mod warehouse_not_active_exception;
pub mod warehouse_not_found_exception;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum WarehouseError {
    #[error("Warehouse not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("Warehouse is not active: {0}")]
    NotActive(uuid::Uuid),
    #[error("Warehouse with code already exists: {0}")]
    DuplicateCode(String),
    #[error("Warehouse {0} has active stock and cannot be deleted")]
    HasActiveStock(uuid::Uuid),
    #[error("Warehouse {0} has associated records and cannot be deleted")]
    HasAssociatedRecords(uuid::Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for WarehouseError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
