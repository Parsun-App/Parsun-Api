use crate::features::sales::invoices::application::debit_notes::dto::response::debit_note_response::DebitNoteResponse;
use crate::features::sales::invoices::application::debit_notes::mappers::debit_note_mapper::DebitNoteMapper;
use crate::features::sales::invoices::domain::{
    entity::debit_note::DebitNoteListFilters,
    exceptions::DebitNoteError,
    repository::debit_note_repository::DebitNoteRepository,
};
use crate::shared::dto::PageResponse;

pub struct GetDebitNotesUseCase<R: DebitNoteRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: DebitNoteRepository> GetDebitNotesUseCase<R> {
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
    ) -> Result<PageResponse<DebitNoteResponse>, DebitNoteError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(200) };
        let filters = DebitNoteListFilters {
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
            .map(DebitNoteMapper::to_projection_response)
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
