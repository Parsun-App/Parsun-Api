#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum CategoryError {
    #[error("Category not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("Category with name already exists: {0}")]
    DuplicateName(String),
    #[error("Cannot deactivate category with id {0} because it has active products")]
    HasActiveProducts(uuid::Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for CategoryError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
