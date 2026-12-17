use uuid::Uuid;

use crate::features::sales::quotes::domain::{
    exceptions::QuoteError, repository::quote_repository::QuoteRepository,
};

pub struct DeleteQuoteUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> DeleteQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<(), QuoteError> {
        let quote = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(QuoteError::NotFound(id))?;
        if !quote.can_be_modified() {
            return Err(QuoteError::State(
                "Quote can only be deleted in DRAFT status".into(),
            ));
        }
        if self.repository.is_linked_to_invoice(id).await? {
            return Err(QuoteError::State(
                "Quote can only be deleted when it is not linked to an invoice".into(),
            ));
        }
        self.repository.delete(id).await
    }
}
