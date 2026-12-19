use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::receivables::application::customer_debt::use_case::customer_debt_action::CustomerDebtAction;
use crate::features::finance::treasury::receivables::application::dto::response::customer_debt_list_response::CustomerDebtListResponse;
use crate::features::finance::treasury::receivables::infrastructure::persistence::adapters::receivables_repository_adapter::ReceivablesRepositoryAdapter;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct SearchCustomerDebtQuery {
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub sort: Option<String>,
    pub action: Option<String>,
    pub status: Option<Vec<String>>,
    pub payment_type: Option<String>,
    pub due_status: Option<String>,
    pub return_status: Option<Vec<String>>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

pub struct SearchCustomerDebtUseCase;

impl SearchCustomerDebtUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(
        &self,
        query: SearchCustomerDebtQuery,
    ) -> FinanceResult<PageResponse<CustomerDebtListResponse>> {
        let action = match query.action.as_deref() {
            Some(value) if !value.is_empty() => Some(
                CustomerDebtAction::parse(value)
                    .ok_or_else(|| FinanceError::Validation(format!("Invalid action: {value}")))?,
            ),
            _ => None,
        };
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        ReceivablesRepositoryAdapter::new()
            .find_customers_with_debt(
                query.search,
                page,
                size,
                query.sort,
                action,
                query.status,
                query.payment_type,
                query.due_status,
                query.return_status,
                query.date_from,
                query.date_to,
            )
            .await
    }
}
