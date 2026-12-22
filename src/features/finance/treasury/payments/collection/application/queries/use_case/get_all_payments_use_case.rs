use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::collection::application::dto::response::payment_list_response::PaymentListResponse;
use crate::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct GetAllPaymentsQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub customer_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub type_filter: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
    pub action: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

pub struct GetAllPaymentsUseCase;

impl GetAllPaymentsUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute_page(&self, query: GetAllPaymentsQuery) -> FinanceResult<PageResponse<PaymentListResponse>> {
        let effective_status = if query.action.is_some() {
            Some("PENDING".to_owned())
        } else if query.type_filter.is_some() && query.status.is_none() {
            query.type_filter
        } else {
            query.status
        };
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = size.clamp(1, 200);
        let (rows, total) = PaymentRepositoryAdapter::new()
            .find_page_with_filters(
                query.date_from,
                query.date_to,
                query.customer_id,
                effective_status,
                query.search,
                page,
                size,
                query.order_by,
                query.order_dir,
            )
            .await?;
        let repository = PaymentRepositoryAdapter::new();
        let mut content = Vec::with_capacity(rows.len());
        for payment in &rows {
            let splits = repository.find_splits(payment.id).await?;
            content.push(PaymentMapper::to_list_response_with_splits(payment, &splits));
        }
        Ok(PageResponse::new(content, total, size, page))
    }
}
