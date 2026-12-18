use uuid::Uuid;

use crate::features::finance::treasury::payables::application::dto::response::supplier_purchase_debt_response::SupplierPurchaseDebtResponse;
use crate::features::finance::treasury::payables::infrastructure::persistence::adapters::payables_repository_adapter::PayablesRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetSupplierPurchasesQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub include_non_debt: Option<bool>,
}

pub struct GetSupplierPurchasesUseCase;

impl GetSupplierPurchasesUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        supplier_id: Uuid,
        query: GetSupplierPurchasesQuery,
    ) -> FinanceResult<PageResponse<SupplierPurchaseDebtResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        PayablesRepositoryAdapter::new()
            .find_supplier_purchases(
                supplier_id,
                query.search,
                query.status,
                page,
                size,
                query.include_non_debt.unwrap_or(false),
            )
            .await
    }
}
