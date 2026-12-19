use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::receivables::application::dto::response::customer_invoice_debt_response::CustomerInvoiceDebtResponse;
use crate::features::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetCustomerInvoicesQuery {
    pub search: Option<String>,
    pub status: Option<Vec<String>>,
    pub return_status: Option<Vec<String>>,
    pub due_status: Option<String>,
    pub payment_type: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub sort: Option<String>,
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
            .find_customer_invoices(
                customer_id,
                query.search,
                query.status,
                query.return_status,
                query.due_status,
                query.payment_type,
                query.date_from,
                query.date_to,
                query.sort,
                page,
                size,
            )
            .await
    }
}
