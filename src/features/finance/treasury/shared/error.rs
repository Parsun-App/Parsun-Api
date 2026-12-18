#[derive(Debug, thiserror::Error)]
pub enum FinanceError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    Infrastructure(String),
}

impl FinanceError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict(message.into())
    }

    pub fn into_http(self) -> laravel::Error {
        let status = match &self {
            Self::Validation(_) => 400,
            Self::NotFound(_) => 404,
            Self::Conflict(_) => 409,
            Self::Forbidden(_) => 403,
            Self::Infrastructure(_) => 500,
        };
        crate::shared::infrastructure::i18n::http_error(status, &self)
    }
}

impl From<laravel::Error> for FinanceError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<uuid::Error> for FinanceError {
    fn from(value: uuid::Error) -> Self {
        Self::Validation(value.to_string())
    }
}

pub type FinanceResult<T> = Result<T, FinanceError>;

pub fn parse_uuid(raw: &str) -> FinanceResult<uuid::Uuid> {
    uuid::Uuid::parse_str(raw).map_err(|_| FinanceError::Validation(format!("Invalid id: {raw}")))
}
