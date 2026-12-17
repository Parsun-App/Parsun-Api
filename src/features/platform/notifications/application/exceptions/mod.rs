#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum NotificationError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for NotificationError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<crate::features::platform::auth::authorization::application::exceptions::AccessError> for NotificationError {
    fn from(value: crate::features::platform::auth::authorization::application::exceptions::AccessError) -> Self {
        use crate::features::platform::auth::authorization::application::exceptions::AccessError;
        match value {
            AccessError::Forbidden(message) => Self::Forbidden(message),
            AccessError::Conflict(message) | AccessError::Validation(message) => Self::Validation(message),
            AccessError::NotFound(message) => Self::NotFound(message),
            AccessError::Infrastructure(message) => Self::Infrastructure(message),
        }
    }
}

impl NotificationError {
    pub fn status(&self) -> u16 {
        match self {
            Self::NotFound(_) => 404,
            Self::Validation(_) => 400,
            Self::Forbidden(_) => 403,
            Self::Infrastructure(_) => 500,
        }
    }
}
