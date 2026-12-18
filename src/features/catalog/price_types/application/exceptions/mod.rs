#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum PriceTypeError {
    #[error("Price type not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("Price type with name already exists: {0}")]
    DuplicateName(String),
    #[error("Price type is in use by products and cannot be deleted: {0}")]
    InUse(uuid::Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for PriceTypeError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
