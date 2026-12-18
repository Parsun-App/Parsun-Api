use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
#[error(
    "No se puede eliminar el producto {0} porque tiene movimientos o documentos asociados (pedidos, facturas, notas, stock, etc.)"
)]
pub struct ProductHasAssociatedRecordsException(pub Uuid);
