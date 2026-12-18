use crate::features::finance::treasury::payment_methods::application::dto::response::payment_method_response::PaymentMethodResponse;
use crate::features::finance::treasury::payment_methods::application::mappers::payment_method_mapper::PaymentMethodMapper;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::payment_methods::infrastructure::persistence::adapters::PaymentMethodRepositoryAdapter;
use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListPaymentMethodsQuery {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

pub struct ListPaymentMethodsUseCase;

impl ListPaymentMethodsUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, query: ListPaymentMethodsQuery) -> FinanceResult<PageResponse<PaymentMethodResponse>> {
        let search = query
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = if size <= 0 { 10 } else { size.min(1000) };
        let delete_only = query.action.as_deref() == Some("DELETE");
        let order = order_fragment(query.order_by.as_deref(), query.order_dir.as_deref());
        let repository = PaymentMethodRepositoryAdapter::new();
        let (rows, total) = repository
            .list(search.as_deref(), query.active, delete_only, page, size, order)
            .await?;
        let content = rows
            .iter()
            .map(|(method, has_records)| PaymentMethodMapper::to_response(method, *has_records))
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}

fn order_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> &'static str {
    let descending = order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc"));
    match (order_by.unwrap_or("name"), descending) {
        ("code", false) => "pm.code ASC",
        ("code", true) => "pm.code DESC",
        ("createdAt", false) => "pm.created_at ASC",
        ("createdAt", true) => "pm.created_at DESC",
        ("updatedAt", false) => "pm.updated_at ASC",
        ("updatedAt", true) => "pm.updated_at DESC",
        (_, false) => "pm.name ASC",
        (_, true) => "pm.name DESC",
    }
}
