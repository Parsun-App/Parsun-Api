use crate::features::sales::invoices::returns::application::dto::response::return_list_response::ReturnListResponse;
use crate::features::sales::invoices::returns::application::mappers::return_mapper::ReturnMapper;
use crate::features::sales::invoices::returns::domain::{
    entity::r#return::ReturnListFilters,
    exceptions::ReturnError,
    repository::return_repository::ReturnRepository,
};
use crate::shared::dto::PageResponse;

pub struct GetAllReturnsUseCase<R: ReturnRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: ReturnRepository> GetAllReturnsUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<uuid::Uuid>,
        invoice_id: Option<uuid::Uuid>,
        search: Option<String>,
        return_type: Option<String>,
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
    ) -> Result<PageResponse<ReturnListResponse>, ReturnError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };
        let filters = ReturnListFilters {
            date_from,
            date_to,
            customer_id,
            invoice_id,
            search,
            return_type,
            page,
            size,
            order_by: order_by.unwrap_or_else(|| "createdAt".into()),
            order_dir: order_dir.unwrap_or_else(|| "desc".into()),
        };
        let (rows, total) = self.repository.find_page(&filters).await?;
        let content = rows.iter().map(ReturnMapper::to_list_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
