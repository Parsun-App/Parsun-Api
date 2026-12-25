#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use app::features::sales::invoices::domain::{
    entity::r#return::{Return, ReturnListFilters, ReturnListProjection},
    exceptions::ReturnError,
    repository::return_repository::ReturnRepository,
};
use uuid::Uuid;

#[derive(Clone, Default)]
pub(crate) struct FakeReturnRepository {
    returns: Arc<Mutex<Vec<Return>>>,
    deleted: Arc<Mutex<Vec<Uuid>>>,
}

impl FakeReturnRepository {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn deleted_ids(&self) -> Vec<Uuid> {
        self.deleted.lock().expect("lock").clone()
    }
}

impl ReturnRepository for FakeReturnRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Return>, ReturnError> {
        Ok(self
            .returns
            .lock()
            .expect("lock")
            .iter()
            .find(|item| item.id() == id)
            .cloned())
    }

    async fn save(&self, returned: &Return) -> Result<Return, ReturnError> {
        let mut returns = self.returns.lock().expect("lock");
        match returns.iter_mut().find(|stored| stored.id() == returned.id()) {
            Some(stored) => *stored = returned.clone(),
            None => returns.push(returned.clone()),
        }
        Ok(returned.clone())
    }

    async fn delete(&self, id: Uuid) -> Result<(), ReturnError> {
        self.deleted.lock().expect("lock").push(id);
        self.returns.lock().expect("lock").retain(|item| item.id() != id);
        Ok(())
    }

    async fn cancel(&self, id: Uuid, _reason: &str, _cancelled_by: Uuid) -> Result<(), ReturnError> {
        self.deleted.lock().expect("lock").push(id);
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, ReturnError> {
        Ok(1)
    }

    async fn find_page(&self, _filters: &ReturnListFilters) -> Result<(Vec<ReturnListProjection>, i64), ReturnError> {
        Ok((Vec::new(), 0))
    }
}
