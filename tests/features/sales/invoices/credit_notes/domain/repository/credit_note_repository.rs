#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use app::features::sales::invoices::credit_notes::domain::{
    entity::credit_note::{CreditNote, CreditNoteListFilters, CreditNoteProjection},
    exceptions::CreditNoteError,
    repository::credit_note_repository::CreditNoteRepository,
};
use uuid::Uuid;

#[derive(Clone, Default)]
pub(crate) struct FakeCreditNoteRepository {
    notes: Arc<Mutex<Vec<CreditNote>>>,
    deleted: Arc<Mutex<Vec<Uuid>>>,
}

impl FakeCreditNoteRepository {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn deleted_ids(&self) -> Vec<Uuid> {
        self.deleted.lock().expect("lock").clone()
    }
}

impl CreditNoteRepository for FakeCreditNoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<CreditNote>, CreditNoteError> {
        Ok(self
            .notes
            .lock()
            .expect("lock")
            .iter()
            .find(|note| note.id() == id)
            .cloned())
    }

    async fn save(&self, note: &CreditNote) -> Result<CreditNote, CreditNoteError> {
        self.notes.lock().expect("lock").push(note.clone());
        Ok(note.clone())
    }

    async fn delete(&self, id: Uuid) -> Result<(), CreditNoteError> {
        self.deleted.lock().expect("lock").push(id);
        self.notes.lock().expect("lock").retain(|note| note.id() != id);
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, CreditNoteError> {
        Ok(1)
    }

    async fn find_page(
        &self,
        _filters: &CreditNoteListFilters,
    ) -> Result<(Vec<CreditNoteProjection>, i64), CreditNoteError> {
        Ok((Vec::new(), 0))
    }
}
