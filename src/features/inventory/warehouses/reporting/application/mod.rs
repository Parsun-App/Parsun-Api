pub mod dto;
pub mod generate_catalog_excel;
pub mod generate_catalog_pdf;
pub mod generate_movements_excel;
pub mod generate_movements_pdf;
pub mod generate_stock_excel;
pub mod generate_stock_pdf;
pub mod get_catalog_report;
pub mod ports;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum ReportError {
    #[error("{0}")]
    Validation(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for ReportError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}
