use laravel::errors::Status;

#[derive(Debug, thiserror::Error, Status)]
pub enum UserError {
    #[error("{0}")]
    #[status(400)]
    Validation(String),
    #[error("{0}")]
    #[status(404)]
    NotFound(String),
    #[error("{0}")]
    #[status(409)]
    Conflict(String),
    #[error("{0}")]
    #[status(401)]
    InvalidCredentials(String),
    #[error("{0}")]
    #[status(403)]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    #[status(500)]
    Infrastructure(String),
}

impl From<laravel::Error> for UserError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<crate::features::platform::auth::authorization::application::exceptions::AccessError> for UserError {
    fn from(value: crate::features::platform::auth::authorization::application::exceptions::AccessError) -> Self {
        use crate::features::platform::auth::authorization::application::exceptions::AccessError;
        match value {
            AccessError::Forbidden(message) => Self::Forbidden(message),
            AccessError::Conflict(message) => Self::Conflict(message),
            AccessError::NotFound(message) => Self::NotFound(message),
            AccessError::Validation(message) => Self::Validation(message),
            AccessError::Infrastructure(message) => Self::Infrastructure(message),
        }
    }
}

impl UserError {
    pub fn status(&self) -> u16 {
        match self {
            Self::Validation(_) => 400,
            Self::NotFound(_) => 404,
            Self::Conflict(_) => 409,
            Self::InvalidCredentials(_) => 401,
            Self::Forbidden(_) => 403,
            Self::Infrastructure(_) => 500,
        }
    }
}
