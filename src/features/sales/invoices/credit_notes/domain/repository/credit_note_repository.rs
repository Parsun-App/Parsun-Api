use uuid::Uuid;

use crate::features::sales::invoices::credit_notes::domain::{
    entity::credit_note::{CreditNote, CreditNoteListFilters, CreditNoteProjection},
    exceptions::CreditNoteError,
};

#[allow(async_fn_in_trait)]
pub trait CreditNoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<CreditNote>, CreditNoteError>;
    async fn save(&self, note: &CreditNote) -> Result<CreditNote, CreditNoteError>;
    async fn delete(&self, id: Uuid) -> Result<(), CreditNoteError>;
    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, CreditNoteError>;
    async fn find_page(
        &self,
        filters: &CreditNoteListFilters,
    ) -> Result<(Vec<CreditNoteProjection>, i64), CreditNoteError>;
}
