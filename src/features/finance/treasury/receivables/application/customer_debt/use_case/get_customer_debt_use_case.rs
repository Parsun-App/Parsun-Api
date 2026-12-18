use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::receivables::application::dto::response::customer_debt_summary_response::CustomerDebtSummaryResponse;
use crate::features::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;

pub struct GetCustomerDebtUseCase;

impl GetCustomerDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, customer_id: Uuid) -> FinanceResult<CustomerDebtSummaryResponse> {
        ReceivablesRepositoryAdapter::new()
            .find_customer_debt(customer_id)
            .await
    }
}
