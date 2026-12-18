use uuid::Uuid;

use crate::features::portal::application::domain::entity::Quote;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::dto::response::QuoteDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::quote_response_mapper::QuoteResponseMapper;

pub struct GetPortalQuoteUseCase<R: PortalRepository> {
    repository: R,
}

pub async fn find_owned_quote<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    id: Uuid,
) -> Result<Quote, PortalError> {
    let quote = repository
        .find_quote_by_id(id)
        .await?
        .ok_or_else(|| PortalError::NotFound(format!("Quote not found with id: {id}")))?;
    PortalAuthorizationService::require_ownership(customer_id, quote.customer_id, "Quote")?;
    Ok(quote)
}

impl<R: PortalRepository> GetPortalQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid, id: Uuid) -> Result<QuoteDetailResponse, PortalError> {
        let quote = find_owned_quote(&self.repository, customer_id, id).await?;
        Ok(QuoteResponseMapper::to_detail_response(&quote))
    }
}
