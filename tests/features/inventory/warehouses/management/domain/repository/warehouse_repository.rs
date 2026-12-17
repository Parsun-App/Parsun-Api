use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use app::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListWarehousesCall {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub delete_only: bool,
    pub page: i64,
    pub size: i64,
    pub order: String,
}

#[derive(Default)]
struct FakeState {
    warehouses: Vec<Warehouse>,
    associated: std::collections::HashSet<Uuid>,
    options: Vec<(Uuid, String)>,
    calls: Vec<ListWarehousesCall>,
    option_calls: Vec<Option<bool>>,
}

#[derive(Clone, Default)]
pub struct FakeWarehouseRepository {
    state: Arc<Mutex<FakeState>>,
}

impl FakeWarehouseRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(warehouses: Vec<Warehouse>) -> Self {
        let repository = Self::new();
        repository.state.lock().expect("lock").warehouses.extend(warehouses);
        repository
    }

    pub fn mark_associated(&self, id: Uuid) {
        self.state.lock().expect("lock").associated.insert(id);
    }

    pub fn set_options(&self, options: Vec<(Uuid, String)>) {
        self.state.lock().expect("lock").options = options;
    }

    pub fn stored(&self) -> Vec<Warehouse> {
        self.state.lock().expect("lock").warehouses.clone()
    }

    pub fn calls(&self) -> Vec<ListWarehousesCall> {
        self.state.lock().expect("lock").calls.clone()
    }

    pub fn option_calls(&self) -> Vec<Option<bool>> {
        self.state.lock().expect("lock").option_calls.clone()
    }
}

impl WarehouseRepository for FakeWarehouseRepository {
    async fn save(&self, warehouse: &Warehouse) -> Result<Warehouse, WarehouseError> {
        let mut state = self.state.lock().expect("lock");
        match state.warehouses.iter_mut().find(|stored| stored.id() == warehouse.id()) {
            Some(stored) => *stored = warehouse.clone(),
            None => state.warehouses.push(warehouse.clone()),
        }
        Ok(warehouse.clone())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Warehouse>, WarehouseError> {
        Ok(self
            .state
            .lock()
            .expect("lock")
            .warehouses
            .iter()
            .find(|warehouse| warehouse.id() == id)
            .cloned())
    }

    async fn exists_by_code(&self, code: &str) -> Result<bool, WarehouseError> {
        Ok(self
            .state
            .lock()
            .expect("lock")
            .warehouses
            .iter()
            .any(|warehouse| warehouse.code().eq_ignore_ascii_case(code)))
    }

    async fn has_associated_records(&self, id: Uuid) -> Result<bool, WarehouseError> {
        Ok(self.state.lock().expect("lock").associated.contains(&id))
    }

    async fn list(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(Warehouse, bool)>, i64), WarehouseError> {
        let mut state = self.state.lock().expect("lock");
        state.calls.push(ListWarehousesCall {
            search: search.map(str::to_owned),
            active,
            delete_only,
            page,
            size,
            order: order.to_owned(),
        });
        let associated = state.associated.clone();
        let filtered: Vec<(Warehouse, bool)> = state
            .warehouses
            .iter()
            .filter(|warehouse| {
                search.is_none_or(|term| {
                    warehouse.name().to_lowercase().contains(&term.to_lowercase())
                        || warehouse.code().to_lowercase().contains(&term.to_lowercase())
                })
            })
            .filter(|warehouse| active.is_none_or(|flag| warehouse.is_active() == flag))
            .map(|warehouse| (warehouse.clone(), !associated.contains(&warehouse.id())))
            .filter(|(_, deletable)| !delete_only || *deletable)
            .collect();
        let total = filtered.len() as i64;
        let size = size.max(1) as usize;
        let start = (page.max(0) as usize) * size;
        let content = filtered.into_iter().skip(start).take(size).collect();
        Ok((content, total))
    }

    async fn options(&self, active: Option<bool>) -> Result<Vec<(Uuid, String)>, WarehouseError> {
        let mut state = self.state.lock().expect("lock");
        state.option_calls.push(active);
        let warehouses = state.warehouses.clone();
        let options = if state.options.is_empty() {
            warehouses
                .iter()
                .filter(|warehouse| active.is_none_or(|flag| warehouse.is_active() == flag))
                .map(|warehouse| (warehouse.id(), warehouse.name().to_owned()))
                .collect()
        } else {
            state.options.clone()
        };
        Ok(options)
    }
}
