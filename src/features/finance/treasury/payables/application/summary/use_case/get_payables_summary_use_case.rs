use crate::features::finance::treasury::payables::application::dto::response::payables_summary_response::PayablesSummaryResponse;
use crate::features::finance::treasury::payables::infrastructure::persistence::adapters::payables_repository_adapter::PayablesRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;

pub struct GetPayablesSummaryUseCase;

impl GetPayablesSummaryUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self) -> FinanceResult<PayablesSummaryResponse> {
        PayablesRepositoryAdapter::new().find_summary().await
    }
}
