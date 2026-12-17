#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum PurchaseError {
    #[error("Purchase not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    InvalidState(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for PurchaseError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
