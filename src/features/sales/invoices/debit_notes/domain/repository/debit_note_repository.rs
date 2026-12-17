use uuid::Uuid;

use crate::features::sales::invoices::debit_notes::domain::{
    entity::debit_note::{DebitNote, DebitNoteListFilters, DebitNoteProjection},
    exceptions::DebitNoteError,
};

#[allow(async_fn_in_trait)]
pub trait DebitNoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<DebitNote>, DebitNoteError>;
    async fn save(&self, note: &DebitNote) -> Result<DebitNote, DebitNoteError>;
    async fn delete(&self, id: Uuid) -> Result<(), DebitNoteError>;
    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, DebitNoteError>;
    async fn find_page(
        &self,
        filters: &DebitNoteListFilters,
    ) -> Result<(Vec<DebitNoteProjection>, i64), DebitNoteError>;
}
