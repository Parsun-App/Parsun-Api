use uuid::Uuid;

use crate::features::portal::application::dto::request::{
    ListPortalQuotesQuery, PortalDocumentSummaryQuery,
};
use crate::features::portal::application::dto::response::{PortalQuoteSummaryResponse, QuoteListResponse};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::mappers::quote_response_mapper::QuoteResponseMapper;
use crate::features::portal::application::domain::repository::*;
use crate::shared::dto::PageResponse;

pub struct ListPortalQuotesUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> ListPortalQuotesUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        customer_id: Uuid,
        query: ListPortalQuotesQuery,
    ) -> Result<PageResponse<QuoteListResponse>, PortalError> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = if size <= 0 { 10 } else { size.min(1000) };
        let status = query
            .status
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let search = query
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let (quotes, total) = self
            .repository
            .list_quotes(
                customer_id,
                query.date_from.as_deref(),
                query.date_to.as_deref(),
                status.as_deref(),
                query.product_id,
                query.category_id,
                search.as_deref(),
                query.order_by.as_deref(),
                query.order_dir.as_deref(),
                page,
                size,
            )
            .await?;
        let content = quotes
            .iter()
            .map(QuoteResponseMapper::to_list_response)
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn get_summary(
        &self,
        customer_id: Uuid,
        query: PortalDocumentSummaryQuery,
    ) -> Result<PortalQuoteSummaryResponse, PortalError> {
        let status = query
            .status
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let (quotes, _) = self
            .repository
            .list_quotes(
                customer_id,
                query.date_from.as_deref(),
                query.date_to.as_deref(),
                status.as_deref(),
                query.product_id,
                query.category_id,
                None,
                None,
                None,
                0,
                1_000_000,
            )
            .await?;
        let pending_count = quotes
            .iter()
            .filter(|quote| quote.status == "DRAFT" || quote.status == "CUSTOMER_DRAFT")
            .count() as i64;
        let total_amount: f64 = quotes.iter().map(|quote| money(&quote.subtotal)).sum();
        Ok(PortalQuoteSummaryResponse {
            pending_count,
            total_amount,
        })
    }
}
