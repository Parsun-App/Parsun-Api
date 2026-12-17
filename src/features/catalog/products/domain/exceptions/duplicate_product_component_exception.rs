use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Duplicate component in request: {0}")]
pub struct DuplicateProductComponentException(pub Uuid);
