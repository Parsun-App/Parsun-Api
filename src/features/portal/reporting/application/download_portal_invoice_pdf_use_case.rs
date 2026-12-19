use uuid::Uuid;

use crate::features::portal::application::domain::repository::PortalRepository;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::reporting::application::portal_pdf_file::PortalPdfFile;
use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::services::generate_invoice_pdf_use_case_impl::GenerateInvoicePdfUseCaseImpl;
use crate::features::sales::invoices::reporting::application::generate_invoice_pdf::use_case::generate_invoice_pdf_use_case::GenerateInvoicePdfUseCase;
use crate::features::sales::invoices::reporting::infrastructure::config as invoice_config;
use crate::shared::infrastructure::i18n::with_locale;
use crate::shared::infrastructure::report::messages::file_name;

pub struct DownloadPortalInvoicePdfUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> DownloadPortalInvoicePdfUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, invoice_id: Uuid) -> Result<PortalPdfFile, PortalError> {
        let invoice = self
            .repository
            .find_invoice_by_id(invoice_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Invoice not found with id: {invoice_id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, invoice.customer_id, "Invoice")?;
        with_locale("es".to_owned(), async move {
            let pdf = GenerateInvoicePdfUseCaseImpl::new(
                invoice_config::query_gateway(),
                invoice_config::invoice_pdf_generator(),
            );
            let bytes = pdf
                .execute(invoice_id)
                .await
                .map_err(|error| PortalError::Infrastructure(error.to_string()))?
                .ok_or_else(|| PortalError::NotFound(format!("Invoice not found with id: {invoice_id}")))?;
            Ok(PortalPdfFile {
                file_name: file_name(
                    "shared.reports.files.invoiceDocument",
                    Some(&invoice_id.to_string()),
                    "pdf",
                ),
                bytes,
            })
        })
        .await
    }
}
