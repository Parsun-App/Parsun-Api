use crate::features::sales::invoices::application::credit_notes::dto::response::credit_note_response::CreditNoteResponse;
use crate::features::sales::invoices::application::credit_notes::mappers::credit_note_mapper::CreditNoteMapper;
use crate::features::sales::invoices::domain::{
    entity::credit_note::CreditNoteListFilters,
    exceptions::CreditNoteError,
    repository::credit_note_repository::CreditNoteRepository,
};
use crate::shared::dto::PageResponse;

pub struct GetCreditNotesUseCase<R: CreditNoteRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: CreditNoteRepository> GetCreditNotesUseCase<R> {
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
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
    ) -> Result<PageResponse<CreditNoteResponse>, CreditNoteError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };
        let filters = CreditNoteListFilters {
            date_from,
            date_to,
            customer_id,
            invoice_id,
            search,
            page,
            size,
            order_by: order_by.unwrap_or_else(|| "createdAt".into()),
            order_dir: order_dir.unwrap_or_else(|| "desc".into()),
        };
        let (rows, total) = self.repository.find_page(&filters).await?;
        let content = rows
            .iter()
            .map(CreditNoteMapper::to_projection_response)
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
