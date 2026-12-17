use crate::features::sales::quotes::application::dto::response::quote_list_response::QuoteListResponse;
use crate::features::sales::quotes::application::mappers::quote_mapper::QuoteMapper;
use crate::features::sales::quotes::domain::{
    entity::quote::QuoteListFilters,
    exceptions::QuoteError,
    repository::quote_repository::QuoteRepository,
};
use crate::shared::dto::PageResponse;

pub struct GetQuotesUseCase<R: QuoteRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: QuoteRepository> GetQuotesUseCase<R> {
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
    ) -> Result<PageResponse<QuoteListResponse>, QuoteError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };
        let mut eligible_for_deletion_only = false;
        let effective_status = match action.as_deref() {
            None => status,
            Some(action) => {
                let eligible = match action {
                    "EDIT" | "CANCEL" | "CONVERT_TO_ORDER" | "CONVERT_TO_INVOICE" | "DELETE" => {
                        "DRAFTS"
                    }
                    other => {
                        return Err(QuoteError::Validation(format!(
                            "Unsupported quote action: {other}"
                        )))
                    }
                };
                if action == "DELETE" {
                    eligible_for_deletion_only = true;
                }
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
        let filters = QuoteListFilters {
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
            eligible_for_deletion_only,
        };
        let (rows, total) = self.repository.find_page(&filters).await?;
        let content = rows.iter().map(QuoteMapper::to_list_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
