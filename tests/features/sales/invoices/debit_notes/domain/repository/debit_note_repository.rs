#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use app::features::sales::invoices::debit_notes::domain::{
    entity::debit_note::{DebitNote, DebitNoteListFilters, DebitNoteProjection},
    exceptions::DebitNoteError,
    repository::debit_note_repository::DebitNoteRepository,
};
use uuid::Uuid;

#[derive(Clone, Default)]
pub(crate) struct FakeDebitNoteRepository {
    notes: Arc<Mutex<Vec<DebitNote>>>,
    deleted: Arc<Mutex<Vec<Uuid>>>,
}

impl FakeDebitNoteRepository {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn deleted_ids(&self) -> Vec<Uuid> {
        self.deleted.lock().expect("lock").clone()
    }
}

impl DebitNoteRepository for FakeDebitNoteRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<DebitNote>, DebitNoteError> {
        Ok(self
            .notes
            .lock()
            .expect("lock")
            .iter()
            .find(|note| note.id() == id)
            .cloned())
    }

    async fn save(&self, note: &DebitNote) -> Result<DebitNote, DebitNoteError> {
        self.notes.lock().expect("lock").push(note.clone());
        Ok(note.clone())
    }

    async fn delete(&self, id: Uuid) -> Result<(), DebitNoteError> {
        self.deleted.lock().expect("lock").push(id);
        self.notes.lock().expect("lock").retain(|note| note.id() != id);
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, DebitNoteError> {
        Ok(1)
    }

    async fn find_page(
        &self,
        _filters: &DebitNoteListFilters,
    ) -> Result<(Vec<DebitNoteProjection>, i64), DebitNoteError> {
        Ok((Vec::new(), 0))
    }
}
