use uuid::Uuid;

use crate::features::finance::treasury::payables::application::dto::response::payable_payment_history_response::PayablePaymentHistoryResponse;
use crate::features::finance::treasury::payables::infrastructure::persistence::adapters::payables_repository_adapter::PayablesRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetPayablePaymentHistoryQuery {
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetSupplierPaymentHistoryQuery {
    pub purchase_id: Option<Uuid>,
    pub page: Option<i64>,
    pub size: Option<i64>,
}

pub struct GetPayablePaymentHistoryUseCase;

impl GetPayablePaymentHistoryUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        query: GetPayablePaymentHistoryQuery,
    ) -> FinanceResult<PageResponse<PayablePaymentHistoryResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        PayablesRepositoryAdapter::new()
            .find_payment_history(query.search, page, size)
            .await
    }

    pub async fn execute_supplier(
        &self,
        supplier_id: Uuid,
        query: GetSupplierPaymentHistoryQuery,
    ) -> FinanceResult<PageResponse<PayablePaymentHistoryResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(100);
        PayablesRepositoryAdapter::new()
            .find_supplier_payment_history(supplier_id, query.purchase_id, page, size)
            .await
    }
}
