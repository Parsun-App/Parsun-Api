use uuid::Uuid;

use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::sales::quotes::application::cancel::request::cancel_quote_request::CancelQuoteRequest;
use crate::features::sales::quotes::domain::{exceptions::QuoteError, repository::quote_repository::QuoteRepository};

pub struct CancelQuoteUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> CancelQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid, request: CancelQuoteRequest) -> Result<(), QuoteError> {
        let mut quote = self.repository.find_by_id(id).await?.ok_or(QuoteError::NotFound(id))?;
        let reason = request
            .reason
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| QuoteError::Validation("Cancellation reason is required".into()))?;
        quote.cancel(&reason)?;
        self.repository.save(&quote).await?;
        NotificationService::notify_customer(
            quote.customer_id(),
            "QUOTE_REJECTED",
            "QUOTE",
            id,
            vec![reason],
        )
        .await?;
        Ok(())
    }
}
