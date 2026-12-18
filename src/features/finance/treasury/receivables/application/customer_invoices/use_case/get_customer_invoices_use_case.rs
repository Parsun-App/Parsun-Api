use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::receivables::application::dto::response::customer_invoice_debt_response::CustomerInvoiceDebtResponse;
use crate::features::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetCustomerInvoicesQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub struct GetCustomerInvoicesUseCase;

impl GetCustomerInvoicesUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        customer_id: Uuid,
        query: GetCustomerInvoicesQuery,
    ) -> FinanceResult<PageResponse<CustomerInvoiceDebtResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        ReceivablesRepositoryAdapter::new()
            .find_customer_invoices(customer_id, query.search, query.status, page, size)
            .await
    }
}
