#[derive(Debug, thiserror::Error)]
pub enum OrderError {
    #[error("Order not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("{0}")]
    InvalidState(String),
    #[error("{0}")]
    Validation(String),
    #[error("Order {0} cannot be deleted because it is in status {1}")]
    CannotDelete(uuid::Uuid, String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for OrderError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<crate::features::inventory::warehouses::stock::application::exceptions::StockError> for OrderError {
    fn from(value: crate::features::inventory::warehouses::stock::application::exceptions::StockError) -> Self {
        use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
        match value {
            StockError::InsufficientStock { .. }
            | StockError::ProductNotInWarehouse { .. }
            | StockError::Validation(_) => Self::InvalidState(value.to_string()),
            _ => Self::Infrastructure(value.to_string()),
        }
    }
}
