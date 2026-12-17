use uuid::Uuid;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum PurchaseReturnError {
    #[error("Purchase return not found with id: {0}")]
    NotFound(Uuid),
    #[error("Purchase not found with id: {0}")]
    PurchaseNotFound(Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    InvalidState(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for PurchaseReturnError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<PurchaseError> for PurchaseReturnError {
    fn from(value: PurchaseError) -> Self {
        match value {
            PurchaseError::NotFound(id) => Self::PurchaseNotFound(id),
            PurchaseError::Validation(message) => Self::Validation(message),
            PurchaseError::InvalidState(message) => Self::InvalidState(message),
            PurchaseError::Infrastructure(message) => Self::Infrastructure(message),
        }
    }
}

impl From<PurchaseReturnError> for PurchaseError {
    fn from(value: PurchaseReturnError) -> Self {
        match value {
            PurchaseReturnError::NotFound(id) | PurchaseReturnError::PurchaseNotFound(id) => {
                PurchaseError::NotFound(id)
            }
            PurchaseReturnError::Validation(message) => PurchaseError::Validation(message),
            PurchaseReturnError::InvalidState(message) => PurchaseError::InvalidState(message),
            PurchaseReturnError::Infrastructure(message) => PurchaseError::Infrastructure(message),
        }
    }
}
