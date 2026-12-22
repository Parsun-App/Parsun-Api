pub mod credit_note_error;
pub mod debit_note_error;
pub mod return_error;

pub use credit_note_error::CreditNoteError;
pub use debit_note_error::DebitNoteError;
pub use return_error::ReturnError;

#[derive(Debug, thiserror::Error)]
pub enum InvoiceError {
    #[error("Invoice not found with id: {0}")]
    NotFound(uuid::Uuid),
    #[error("{0}")]
    InvalidState(String),
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for InvoiceError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

impl From<crate::features::inventory::warehouses::stock::application::exceptions::StockError> for InvoiceError {
    fn from(value: crate::features::inventory::warehouses::stock::application::exceptions::StockError) -> Self {
        use crate::features::inventory::warehouses::stock::application::exceptions::StockError;
        match value {
            StockError::InsufficientStock { .. }
            | StockError::ProductNotInWarehouse { .. }
            | StockError::Validation(_) => Self::InvalidState(value.to_string()),
            _ => Self::Infrastructure(value.to_string()),
        }
    }
}

pub fn status_label(status: &str) -> &'static str {
    match status {
        "DRAFT" => "Borrador",
        "PAID" => "Pagada",
        "PENDING_PAYMENT" => "Pendiente de Pago",
        "PARTIALLY_PAID" => "Parcialmente Pagada",
        "FULLY_RETURNED" => "Totalmente Devuelta",
        "CANCELLED" => "Cancelada",
        _ => "",
    }
}
