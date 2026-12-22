use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::receivables::application::dto::response::pending_payment_response::PendingPaymentResponse;
use crate::features::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetPaymentHistoryQuery {
    pub search: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub customer_ids: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetCustomerPaymentHistoryQuery {
    pub invoice_id: Option<Uuid>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub struct GetPaymentHistoryUseCase;

impl GetPaymentHistoryUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, query: GetPaymentHistoryQuery) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        ReceivablesRepositoryAdapter::new()
            .find_payment_history(
                query.search,
                query.kind,
                query.customer_ids,
                query.date_from,
                query.date_to,
                page,
                size,
            )
            .await
    }

    pub async fn execute_customer(
        &self,
        customer_id: Uuid,
        query: GetCustomerPaymentHistoryQuery,
    ) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(100);
        ReceivablesRepositoryAdapter::new()
            .find_customer_payment_history(customer_id, query.invoice_id, page, size)
            .await
    }
}

pub struct GetPendingPaymentsUseCase;

impl GetPendingPaymentsUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, query: GetPaymentHistoryQuery) -> FinanceResult<PageResponse<PendingPaymentResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(50).clamp(1, 500);
        ReceivablesRepositoryAdapter::new()
            .find_pending_payments(query.search, page, size)
            .await
    }
}
