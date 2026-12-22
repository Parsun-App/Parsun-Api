#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum PortalError {
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for PortalError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<crate::features::inventory::warehouses::stock::application::exceptions::StockError> for PortalError {
    fn from(value: crate::features::inventory::warehouses::stock::application::exceptions::StockError) -> Self {
        use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
        match value {
            StockError::InsufficientStock { .. }
            | StockError::ProductNotInWarehouse { .. }
            | StockError::Validation(_) => Self::Conflict(value.to_string()),
            _ => Self::Infrastructure(value.to_string()),
        }
    }
}
