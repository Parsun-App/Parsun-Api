#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum EmailVerificationError {
    #[error("{0}")]
    InvalidToken(String),
    #[error("{0}")]
    ExpiredToken(String),
    #[error("{0}")]
    UsedToken(String),
    #[error("{0}")]
    RateLimited(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for EmailVerificationError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl EmailVerificationError {
    pub fn status(&self) -> u16 {
        match self {
            Self::InvalidToken(_) | Self::ExpiredToken(_) | Self::Validation(_) => 400,
            Self::UsedToken(_) | Self::RateLimited(_) => 409,
            Self::NotFound(_) => 404,
            Self::Infrastructure(_) => 500,
        }
    }
}
