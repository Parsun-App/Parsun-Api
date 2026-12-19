use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::request::ListPortalInvoicesQuery;
use crate::features::portal::application::dto::response::{PortalInvoiceListResponse, PortalInvoiceSummaryResponse};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::portal_invoice_mapper::PortalInvoiceMapper;
use crate::shared::dto::PageResponse;

pub struct ListPortalInvoicesUseCase<R: PortalRepository> {
    repository: R,
}

fn parse_list(value: &Option<String>) -> Option<Vec<String>> {
    let items: Vec<String> = value
        .as_deref()
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if items.is_empty() { None } else { Some(items) }
}

impl<R: PortalRepository> ListPortalInvoicesUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        customer_id: Uuid,
        query: ListPortalInvoicesQuery,
    ) -> Result<PageResponse<PortalInvoiceListResponse>, PortalError> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = if size <= 0 { 10 } else { size.min(1000) };
        let statuses = parse_list(&query.statuses)
            .unwrap_or_else(|| vec!["PENDING_PAYMENT".to_owned(), "PARTIALLY_PAID".to_owned()]);
        let return_status = parse_list(&query.return_status);
        let search = query
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let (invoices, total) = self
            .repository
            .list_invoices(
                customer_id,
                query.date_from.as_deref(),
                query.date_to.as_deref(),
                &statuses,
                return_status.as_deref(),
                query.product_id,
                query.category_id,
                search.as_deref(),
                query.order_by.as_deref(),
                query.order_dir.as_deref(),
                page,
                size,
            )
            .await?;
        let content = invoices.iter().map(PortalInvoiceMapper::to_list_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn execute_list(&self, customer_id: Uuid) -> Result<Vec<PortalInvoiceListResponse>, PortalError> {
        let statuses = vec!["PENDING_PAYMENT".to_owned(), "PARTIALLY_PAID".to_owned()];
        let (invoices, _) = self
            .repository
            .list_invoices(
                customer_id,
                None,
                None,
                &statuses,
                None,
                None,
                None,
                None,
                None,
                None,
                0,
                1_000_000,
            )
            .await?;
        Ok(invoices.iter().map(PortalInvoiceMapper::to_list_response).collect())
    }

    pub async fn get_summary(&self, customer_id: Uuid) -> Result<PortalInvoiceSummaryResponse, PortalError> {
        let invoices = self.execute_list(customer_id).await?;
        let mut total_debt = 0.0_f64;
        let mut pending_count = 0_i64;
        let mut total_pending_approval = 0.0_f64;
        for invoice in &invoices {
            if matches!(
                invoice.status.as_str(),
                "PENDING_PAYMENT" | "PARTIALLY_PAID" | "OVERDUE"
            ) {
                total_debt += invoice.total - invoice.paid_amount;
                pending_count += 1;
            }
            total_pending_approval += invoice.pending_approval_amount;
        }
        let available_balance =
            crate::features::portal::application::mappers::money(&self.repository.customer_balance(customer_id).await?);
        Ok(PortalInvoiceSummaryResponse {
            total_debt,
            pending_count,
            paid_this_month: 0.0,
            pending_approval_amount: total_pending_approval,
            available_balance,
        })
    }
}
