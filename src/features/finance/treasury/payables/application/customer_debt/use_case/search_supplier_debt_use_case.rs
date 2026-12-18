use crate::features::finance::treasury::payables::application::customer_debt::use_case::supplier_debt_action::SupplierDebtAction;
use crate::features::finance::treasury::payables::application::dto::response::supplier_debt_list_response::SupplierDebtListResponse;
use crate::features::finance::treasury::payables::infrastructure::persistence::adapters::payables_repository_adapter::PayablesRepositoryAdapter;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct SearchSupplierDebtQuery {
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub sort: Option<String>,
    pub action: Option<String>,
}

pub struct SearchSupplierDebtUseCase;

impl SearchSupplierDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        query: SearchSupplierDebtQuery,
    ) -> FinanceResult<PageResponse<SupplierDebtListResponse>> {
        let action = match query.action.as_deref() {
            Some(value) if !value.is_empty() => Some(
                SupplierDebtAction::parse(value)
                    .ok_or_else(|| FinanceError::Validation(format!("Invalid action: {value}")))?,
            ),
            _ => None,
        };
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        PayablesRepositoryAdapter::new()
            .find_suppliers_with_debt(query.search, page, size, query.sort, action)
            .await
    }
}
