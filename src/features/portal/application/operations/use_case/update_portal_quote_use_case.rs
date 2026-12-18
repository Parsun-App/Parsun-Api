use uuid::Uuid;

use super::get_portal_quote_use_case::find_owned_quote;
use super::line_support::{build_quote_lines, zero};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::request::UpdatePortalQuoteRequest;
use crate::features::portal::application::dto::response::QuoteDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::quote_response_mapper::QuoteResponseMapper;

pub struct UpdatePortalQuoteUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> UpdatePortalQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        id: Uuid,
        request: UpdatePortalQuoteRequest,
    ) -> Result<QuoteDetailResponse, PortalError> {
        let mut quote = find_owned_quote(&self.repository, customer_id, id).await?;
        if quote.status != "DRAFT" && quote.status != "CUSTOMER_DRAFT" {
            return Err(PortalError::Validation(
                "Quote can only be modified in DRAFT status".into(),
            ));
        }
        let raw_lines = request
            .lines
            .unwrap_or_default()
            .into_iter()
            .map(|line| (line.product_id, line.quantity, line.unit_price))
            .collect();
        let lines = build_quote_lines(&self.repository, customer_id, raw_lines).await?;
        let subtotal = lines
            .iter()
            .map(|line| line.line_total.clone())
            .fold(zero(), |acc, value| acc + value);
        quote.lines = lines;
        quote.subtotal = subtotal;
        self.repository.update_quote_header(&quote).await?;
        self.repository.replace_quote_lines(&quote).await?;
        let persisted = self
            .repository
            .find_quote_by_id(id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Quote not found with id: {id}")))?;
        Ok(QuoteResponseMapper::to_detail_response(&persisted))
    }
}
