#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum MfaError {
    #[error("{0}")]
    InvalidCredentials(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for MfaError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl MfaError {
    pub fn status(&self) -> u16 {
        match self {
            Self::InvalidCredentials(_) => 401,
            Self::Validation(_) => 400,
            Self::NotFound(_) => 404,
            Self::Forbidden(_) => 403,
            Self::Infrastructure(_) => 500,
        }
    }
}
