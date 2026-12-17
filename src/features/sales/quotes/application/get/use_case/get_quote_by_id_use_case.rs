use uuid::Uuid;

use crate::features::sales::quotes::application::dto::response::quote_detail_response::QuoteDetailResponse;
use crate::features::sales::quotes::application::mappers::quote_mapper::QuoteMapper;
use crate::features::sales::quotes::domain::{
    exceptions::QuoteError, repository::quote_repository::QuoteRepository,
};

pub struct GetQuoteByIdUseCase<R: QuoteRepository> {
    repository: R,
}

impl<R: QuoteRepository> GetQuoteByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<QuoteDetailResponse, QuoteError> {
        let quote = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(QuoteError::NotFound(id))?;
        Ok(QuoteMapper::to_detail_response(&quote))
    }
}
