use uuid::Uuid;

use super::get_portal_quote_use_case::find_owned_quote;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::CancelPortalQuoteRequest;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub struct CancelPortalQuoteUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> CancelPortalQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        id: Uuid,
        request: CancelPortalQuoteRequest,
    ) -> Result<(), PortalError> {
        let quote = find_owned_quote(&self.repository, customer_id, id).await?;
        let reason = request
            .reason
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| PortalError::Validation("Cancellation reason is required".into()))?;
        if reason.chars().count() > 500 {
            return Err(PortalError::Validation("Reason must be at most 500 characters".into()));
        }
        if quote.status != "DRAFT" && quote.status != "CUSTOMER_DRAFT" {
            return Err(PortalError::Validation(format!(
                "Cannot transition from {} to CANCELLED",
                quote.status
            )));
        }
        self.repository.cancel_quote(id, &reason).await?;
        let (kind, title_key, message_key) = NotificationService::quote_cancelled();
        NotificationService::notify_admins_with_keys(
            kind,
            title_key,
            message_key,
            vec![quote.customer_name, quote.quote_number, reason],
            "QUOTE",
            quote.id,
        )
        .await
    }
}
