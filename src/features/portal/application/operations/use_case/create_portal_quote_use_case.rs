use uuid::Uuid;

use super::line_support::{build_quote_lines, current_year, validate_notes, zero};
use crate::features::portal::application::domain::entity::Quote;
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::notification_service::NotificationService;
use crate::features::portal::application::dto::request::CreatePortalQuoteRequest;
use crate::features::portal::application::dto::response::QuoteDetailResponse;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::quote_response_mapper::QuoteResponseMapper;

pub struct CreatePortalQuoteUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> CreatePortalQuoteUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        request: CreatePortalQuoteRequest,
    ) -> Result<QuoteDetailResponse, PortalError> {
        validate_notes(request.notes.as_deref())?;
        let raw_lines = request
            .lines
            .unwrap_or_default()
            .into_iter()
            .map(|line| (line.product_id, line.quantity, line.unit_price))
            .collect();
        let lines = build_quote_lines(&self.repository, customer_id, raw_lines).await?;
        let customer = self
            .repository
            .find_customer_auth_by_id(customer_id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Customer not found: {customer_id}")))?;
        let subtotal = lines
            .iter()
            .map(|line| line.line_total.clone())
            .fold(zero(), |acc, value| acc + value);
        let year = current_year();
        let sequence = self.repository.next_quote_number(year).await?;
        let quote = Quote {
            id: Uuid::new_v4(),
            quote_number: format!("PRE-{year}-{sequence:04}"),
            customer_id,
            customer_name: customer.legal_name.clone(),
            customer_rif: customer.rif,
            created_by: Some(customer_id),
            created_by_name: Some(customer.legal_name),
            status: "CUSTOMER_DRAFT".into(),
            expiry_date: request.expiry_date,
            notes: request.notes,
            subtotal,
            order_id: None,
            order_number: None,
            invoice_id: None,
            invoice_number: None,
            cancelled_at: None,
            cancelled_reason: None,
            created_at: String::new(),
            updated_at: String::new(),
            stock_assigned: false,
            lines,
        };
        self.repository.insert_quote(&quote).await?;
        let (kind, title, message) = NotificationService::quote_created();
        NotificationService::notify_admins(kind, title, message, "QUOTE", quote.id).await?;
        let persisted = self
            .repository
            .find_quote_by_id(quote.id)
            .await?
            .ok_or_else(|| PortalError::NotFound(format!("Quote not found with id: {}", quote.id)))?;
        Ok(QuoteResponseMapper::to_detail_response(&persisted))
    }
}
