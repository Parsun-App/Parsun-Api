use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::operations::use_case::line_support::normalize_status_filter;
use crate::features::portal::application::dto::request::{ListPortalPaymentsQuery, PaymentSummaryQuery};
use crate::features::portal::application::dto::response::{PaymentListResponse, PortalPaymentSummaryResponse};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;
use crate::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;
use crate::shared::dto::PageResponse;

pub struct ListPortalPaymentsUseCase<R: PortalRepository> {
    repository: R,
}

fn effective_status(status: &Option<String>, payment_type: &Option<String>) -> Option<String> {
    normalize_status_filter(status.as_deref()).or_else(|| normalize_status_filter(payment_type.as_deref()))
}

impl<R: PortalRepository> ListPortalPaymentsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        customer_id: Uuid,
        query: ListPortalPaymentsQuery,
    ) -> Result<PageResponse<PaymentListResponse>, PortalError> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = if size <= 0 { 10 } else { size.min(1000) };
        let status = effective_status(&query.status, &query.payment_type);
        let payment_type = query
            .payment_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let search = query
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let (payments, total) = self
            .repository
            .list_payments(
                customer_id,
                query.date_from.as_deref(),
                query.date_to.as_deref(),
                payment_type.as_deref(),
                status.as_deref(),
                search.as_deref(),
                query.order_by.as_deref(),
                query.order_dir.as_deref(),
                page,
                size,
            )
            .await?;
        let mut content = Vec::with_capacity(payments.len());
        for payment in &payments {
            let splits = self.repository.find_payment_splits(payment.id).await?;
            content.push(PaymentResponseMapper::to_list_response_with_splits(payment, &splits));
        }
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn get_summary(
        &self,
        customer_id: Uuid,
        query: PaymentSummaryQuery,
    ) -> Result<PortalPaymentSummaryResponse, PortalError> {
        let status = effective_status(&query.status, &query.payment_type);
        let payment_type = query
            .payment_type
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let payments = self
            .repository
            .list_all_payments(
                customer_id,
                query.date_from.as_deref(),
                query.date_to.as_deref(),
                payment_type.as_deref(),
                status.as_deref(),
            )
            .await?;
        let applied_total: f64 = payments
            .iter()
            .filter(|payment| payment.status == "APPLIED")
            .map(|payment| money(&payment.amount))
            .sum();
        let pending_total: f64 = payments
            .iter()
            .filter(|payment| payment.status == "PENDING")
            .map(|payment| money(&payment.amount))
            .sum();
        let status_missing = normalize_status_filter(query.status.as_deref()).is_none();
        let total_payments = if status_missing {
            payments.iter().filter(|payment| payment.status == "APPLIED").count() as i64
        } else {
            payments.len() as i64
        };
        Ok(PortalPaymentSummaryResponse {
            applied_total,
            pending_total,
            total_payments,
        })
    }
}
