use crate::features::sales::orders::application::dto::response::order_list_response::OrderListResponse;
use crate::features::sales::orders::application::mappers::order_mapper::OrderMapper;
use crate::features::sales::orders::domain::{
    entity::order::OrderListFilters,
    exceptions::OrderError,
    repository::order_repository::OrderRepository,
};
use crate::shared::dto::PageResponse;

pub struct GetOrdersUseCase<R: OrderRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: OrderRepository> GetOrdersUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<uuid::Uuid>,
        status: Option<String>,
        product_id: Option<uuid::Uuid>,
        category_id: Option<uuid::Uuid>,
        search: Option<String>,
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
        action: Option<String>,
    ) -> Result<PageResponse<OrderListResponse>, OrderError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };
        let effective_status = match action.as_deref() {
            None => status,
            Some(action) => {
                let eligible = match action {
                    "EDIT" | "CONFIRM" | "DELETE" => "DRAFTS",
                    "CANCEL" | "CONVERT_TO_INVOICE" => "CONFIRMED",
                    other => {
                        return Err(OrderError::Validation(format!(
                            "Unsupported order action: {other}"
                        )))
                    }
                };
                if let Some(current) = status.as_deref().filter(|value| {
                    !value.trim().is_empty() && !value.eq_ignore_ascii_case("ALL")
                }) {
                    let matches = current.eq_ignore_ascii_case(eligible)
                        || (eligible == "DRAFTS"
                            && (current.eq_ignore_ascii_case("DRAFT")
                                || current.eq_ignore_ascii_case("CUSTOMER_DRAFT")));
                    if !matches {
                        return Ok(PageResponse::new(Vec::new(), 0, size, page));
                    }
                }
                Some(eligible.to_owned())
            }
        };

        let filters = OrderListFilters {
            date_from,
            date_to,
            customer_id,
            status: effective_status,
            product_id,
            category_id,
            search,
            page,
            size,
            order_by: order_by.unwrap_or_else(|| "createdAt".into()),
            order_dir: order_dir.unwrap_or_else(|| "desc".into()),
        };
        let (rows, total) = self.repository.find_page(&filters).await?;
        let content = rows.iter().map(OrderMapper::to_list_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
