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
