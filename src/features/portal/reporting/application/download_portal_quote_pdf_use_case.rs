use uuid::Uuid;

use crate::features::portal::application::domain::repository::PortalRepository;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::reporting::application::portal_pdf_file::PortalPdfFile;
use crate::features::sales::quotes::reporting::application::generate_quote_pdf::services::generate_quote_pdf_use_case_impl::GenerateQuotePdfUseCaseImpl;
use crate::features::sales::quotes::reporting::application::generate_quote_pdf::use_case::generate_quote_pdf_use_case::GenerateQuotePdfUseCase;
use crate::features::sales::quotes::reporting::infrastructure::config as quote_config;
use crate::shared::infrastructure::i18n::with_locale;
use crate::shared::infrastructure::report::messages::file_name;

pub struct DownloadPortalQuotePdfUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> DownloadPortalQuotePdfUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, quote_id: Uuid) -> Result<PortalPdfFile, PortalError> {
        let quote = self
            .repository
            .find_quote_by_id(quote_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Quote not found with id: {quote_id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, quote.customer_id, "Quote")?;
        with_locale("es".to_owned(), async move {
            let pdf =
                GenerateQuotePdfUseCaseImpl::new(quote_config::query_gateway(), quote_config::quote_pdf_generator());
            let bytes = pdf
                .execute(quote_id)
                .await
                .map_err(|error| PortalError::Infrastructure(error.to_string()))?
                .ok_or_else(|| PortalError::NotFound(format!("Quote not found with id: {quote_id}")))?;
            Ok(PortalPdfFile {
                file_name: file_name("shared.reports.files.quoteDocument", Some(&quote_id.to_string()), "pdf"),
                bytes,
            })
        })
        .await
    }
}
