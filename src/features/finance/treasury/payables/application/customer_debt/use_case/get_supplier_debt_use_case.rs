use uuid::Uuid;

use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_summary_response::SupplierDebtSummaryResponse;
use crate::features::finance::treasury::payables::infrastructure::persistence::adapters::payables_repository_adapter::PayablesRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;

pub struct GetSupplierDebtUseCase;

impl GetSupplierDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, supplier_id: Uuid) -> FinanceResult<SupplierDebtSummaryResponse> {
        PayablesRepositoryAdapter::new().find_supplier_debt(supplier_id).await
    }
}
