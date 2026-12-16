use crate::finance::treasury::shared::error::FinanceResult;
use crate::finance::treasury::receivables::application::dto::response::receivables_summary_response::ReceivablesSummaryResponse;
use crate::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;

pub struct GetReceivablesSummaryUseCase;

impl GetReceivablesSummaryUseCase {
    pub fn new() -> Self { Self }

    pub async fn execute(&self) -> FinanceResult<ReceivablesSummaryResponse> {
        ReceivablesRepositoryAdapter::new().find_summary().await
    }
}
