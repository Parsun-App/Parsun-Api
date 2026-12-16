use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error("Composite product with id {0} cannot be used as a component")]
pub struct CompositeProductCannotBeComponentException(pub Uuid);
