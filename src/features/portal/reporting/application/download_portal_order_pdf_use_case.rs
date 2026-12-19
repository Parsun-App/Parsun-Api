use uuid::Uuid;

use crate::features::portal::application::domain::repository::PortalRepository;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::reporting::application::portal_pdf_file::PortalPdfFile;
use crate::features::sales::orders::reporting::application::generate_order_pdf::services::generate_order_pdf_use_case_impl::GenerateOrderPdfUseCaseImpl;
use crate::features::sales::orders::reporting::application::generate_order_pdf::use_case::generate_order_pdf_use_case::GenerateOrderPdfUseCase;
use crate::features::sales::orders::reporting::infrastructure::config as order_config;
use crate::shared::infrastructure::i18n::with_locale;
use crate::shared::infrastructure::report::messages::file_name;

pub struct DownloadPortalOrderPdfUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> DownloadPortalOrderPdfUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, order_id: Uuid) -> Result<PortalPdfFile, PortalError> {
        let order = self
            .repository
            .find_order_by_id(order_id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {order_id}")))?;
        PortalAuthorizationService::require_ownership(customer_id, order.customer_id, "Order")?;
        with_locale("es".to_owned(), async move {
            let pdf =
                GenerateOrderPdfUseCaseImpl::new(order_config::query_gateway(), order_config::order_pdf_generator());
            let bytes = pdf
                .execute(order_id)
                .await
                .map_err(|error| PortalError::Infrastructure(error.to_string()))?
                .ok_or_else(|| PortalError::NotFound(format!("Order not found with id: {order_id}")))?;
            Ok(PortalPdfFile {
                file_name: file_name("shared.reports.files.orderDocument", Some(&order_id.to_string()), "pdf"),
                bytes,
            })
        })
        .await
    }
}
