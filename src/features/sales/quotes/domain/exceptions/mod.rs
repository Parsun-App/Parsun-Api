#[derive(Debug, thiserror::Error)]
pub enum QuoteError {
    #[error("Quote not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("{0}")]
    State(String),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for QuoteError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<crate::features::inventory::warehouses::stock::application::exceptions::StockError> for QuoteError {
    fn from(value: crate::features::inventory::warehouses::stock::application::exceptions::StockError) -> Self {
        use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
        match value {
            StockError::InsufficientStock { .. }
            | StockError::ProductNotInWarehouse { .. }
            | StockError::Validation(_) => Self::State(value.to_string()),
            _ => Self::Infrastructure(value.to_string()),
        }
    }
}
