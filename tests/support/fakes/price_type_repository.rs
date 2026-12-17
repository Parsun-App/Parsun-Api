use std::sync::{Arc, Mutex};

use app::features::catalog::price_types::application::exceptions::PriceTypeError;
use app::features::catalog::price_types::domain::{entity::PriceType, repository::PriceTypeRepository};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPriceTypesCall {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub delete_only: bool,
    pub page: i64,
    pub size: i64,
    pub order: String,
}

#[derive(Default, Clone)]
pub struct FakePriceTypeRepository {
    price_types: Arc<Mutex<Vec<PriceType>>>,
    in_use: Arc<Mutex<bool>>,
    deleted: Arc<Mutex<Vec<Uuid>>>,
    last_call: Arc<Mutex<Option<ListPriceTypesCall>>>,
}

impl FakePriceTypeRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(price_types: Vec<PriceType>) -> Self {
        Self {
            price_types: Arc::new(Mutex::new(price_types)),
            ..Self::default()
        }
    }

    pub fn with_in_use(self, in_use: bool) -> Self {
        *self.in_use.lock().expect("lock") = in_use;
        self
    }

    pub fn last_call(&self) -> Option<ListPriceTypesCall> {
        self.last_call.lock().expect("lock").clone()
    }

    pub fn deleted(&self) -> Vec<Uuid> {
        self.deleted.lock().expect("lock").clone()
    }

    pub fn stored(&self) -> Vec<PriceType> {
        self.price_types.lock().expect("lock").clone()
    }
}

impl PriceTypeRepository for FakePriceTypeRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, PriceTypeError> {
        Ok(self
            .price_types
            .lock()
            .expect("lock")
            .iter()
            .any(|price_type| price_type.name().eq_ignore_ascii_case(name)))
    }

    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, PriceTypeError> {
        Ok(self
            .price_types
            .lock()
            .expect("lock")
            .iter()
            .any(|price_type| price_type.id() != exclude && price_type.name().eq_ignore_ascii_case(name)))
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<PriceType>, PriceTypeError> {
        Ok(self
            .price_types
            .lock()
            .expect("lock")
            .iter()
            .find(|price_type| price_type.id() == id)
            .cloned())
    }

    async fn save(&self, price_type: &PriceType) -> Result<PriceType, PriceTypeError> {
        let mut price_types = self.price_types.lock().expect("lock");
        match price_types.iter_mut().find(|stored| stored.id() == price_type.id()) {
            Some(stored) => *stored = price_type.clone(),
            None => price_types.push(price_type.clone()),
        }
        Ok(price_type.clone())
    }

    async fn delete(&self, id: Uuid) -> Result<(), PriceTypeError> {
        self.price_types
            .lock()
            .expect("lock")
            .retain(|price_type| price_type.id() != id);
        self.deleted.lock().expect("lock").push(id);
        Ok(())
    }

    async fn is_in_use(&self, _id: Uuid) -> Result<bool, PriceTypeError> {
        Ok(*self.in_use.lock().expect("lock"))
    }

    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(PriceType, bool)>, i64), PriceTypeError> {
        *self.last_call.lock().expect("lock") = Some(ListPriceTypesCall {
            search: search.map(str::to_owned),
            active,
            delete_only,
            page,
            size,
            order: order.to_owned(),
        });
        let price_types = self.price_types.lock().expect("lock");
        let filtered: Vec<(PriceType, bool)> = price_types
            .iter()
            .filter(|price_type| {
                search.is_none_or(|term| price_type.name().to_lowercase().contains(&term.to_lowercase()))
            })
            .filter(|price_type| active.is_none_or(|flag| price_type.active() == flag))
            .cloned()
            .map(|price_type| (price_type, !*self.in_use.lock().expect("lock")))
            .collect();
        let total = filtered.len() as i64;
        let start = (page.max(0) * size.max(1)) as usize;
        let end = start.saturating_add(size.max(1) as usize).min(filtered.len());
        let rows = if start >= filtered.len() {
            Vec::new()
        } else {
            filtered[start..end].to_vec()
        };
        Ok((rows, total))
    }
}
