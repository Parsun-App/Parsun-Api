#[derive(Debug, thiserror::Error)]
pub enum CreditNoteError {
    #[error("Credit note not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("{0}")]
    InvalidState(String),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for CreditNoteError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
