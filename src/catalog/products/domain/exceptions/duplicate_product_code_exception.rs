#[derive(Debug, thiserror::Error)]
#[error("Product with code already exists: {0}")]
pub struct DuplicateProductCodeException(pub String);
