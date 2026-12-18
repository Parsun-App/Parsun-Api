use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;
use uuid::Uuid;
pub use crate::features::sales::invoices::reporting::application::dto::model::invoice_report_query::InvoicesReportPdfQuery;
use crate::features::sales::invoices::domain::exceptions::InvoiceError;
use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::services::generate_invoice_pdf_use_case_impl::GenerateInvoicePdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::use_case::generate_invoice_pdf_use_case::GenerateInvoicePdfUseCase;
use crate::features::sales::invoices::reporting::application::generate_invoices_report_pdf::services::generate_invoices_report_pdf_use_case_impl::GenerateInvoicesReportPdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_invoices_report_pdf::use_case::generate_invoices_report_pdf_use_case::GenerateInvoicesReportPdfUseCase;
use crate::features::sales::invoices::reporting::infrastructure::config;
use crate::shared::infrastructure::report::messages::file_name;
use crate::shared::infrastructure::security::JwtUser;

pub(crate) fn parse_id(raw: String) -> laravel::Result<Uuid> {
    Uuid::parse_str(&raw).map_err(|_| {
        crate::shared::infrastructure::i18n::http_error(
            400,
            InvoiceError::Validation(format!("Invalid invoice id: {raw}")),
        )
    })
}
