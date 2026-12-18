use uuid::Uuid;

use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::features::finance::treasury::payments::payable::application::dto::response::supplier_payment_response::SupplierPaymentResponse;
use crate::features::finance::treasury::payments::payable::application::mappers::supplier_payment_mapper::SupplierPaymentMapper;
use crate::features::finance::treasury::payments::payable::infrastructure::persistence::adapters::supplier_payment_repository_adapter::SupplierPaymentRepositoryAdapter;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListSupplierPaymentsQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub supplier_id: Option<Uuid>,
    pub status: Option<String>,
    pub search: Option<String>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
}

pub struct ListSupplierPaymentsUseCase;

impl ListSupplierPaymentsUseCase {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute_page(
        &self,
        query: ListSupplierPaymentsQuery,
    ) -> FinanceResult<PageResponse<SupplierPaymentResponse>> {
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = size.clamp(1, 200);
        let (rows, total) = SupplierPaymentRepositoryAdapter::new()
            .find_page_with_filters(
                query.date_from,
                query.date_to,
                query.supplier_id,
                query.status,
                query.search,
                page,
                size,
                query.order_by,
                query.order_dir,
            )
            .await?;
        let content = rows.iter().map(SupplierPaymentMapper::to_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
