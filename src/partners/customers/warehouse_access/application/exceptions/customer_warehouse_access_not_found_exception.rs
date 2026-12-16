use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum WarehouseAccessError {
    #[error("Customer {0} does not have access to warehouse {1}")]
    NotFound(Uuid, Uuid),
    #[error("Customer {0} already has access to warehouse {1}")]
    AlreadyExists(Uuid, Uuid),
    #[error("{0}")]
    CustomerNotFound(String),
    #[error("Warehouse not found with id: {0}")]
    WarehouseNotFound(Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for WarehouseAccessError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
