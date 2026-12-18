use uuid::Uuid;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum ProductError {
    #[error("Product not found with id: {0}")]
    NotFound(Uuid),
    #[error("Product with code already exists: {0}")]
    DuplicateCode(String),
    #[error("Duplicate component in request: {0}")]
    DuplicateComponent(Uuid),
    #[error("Composite product with id {0} cannot be used as a component")]
    CompositeCannotBeComponent(Uuid),
    #[error(
        "No se puede eliminar el producto {0} porque tiene movimientos o documentos asociados (pedidos, facturas, notas, stock, etc.)"
    )]
    HasAssociatedRecords(Uuid),
    #[error("Product with id {0} cannot be deleted because it has active stock in warehouses")]
    HasStock(Uuid),
    #[error("Category not found with id: {0}")]
    CategoryNotFound(Uuid),
    #[error("Price type not found with id: {0}")]
    PriceTypeNotFound(Uuid),
    #[error("{0}")]
    CustomerNotFound(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for ProductError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
