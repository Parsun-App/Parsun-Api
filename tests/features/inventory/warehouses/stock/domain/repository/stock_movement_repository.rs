use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::domain::entity::stock_movement::StockMovement;
use app::features::inventory::warehouses::stock::domain::repository::stock_movement_repository::StockMovementRepository;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use uuid::Uuid;

#[derive(Default)]
struct FakeMovementState {
    movements: Vec<StockMovement>,
    paged_calls: Vec<(Uuid, Option<Uuid>, Option<MovementType>, i64, i64)>,
}

#[derive(Clone, Default)]
pub struct FakeStockMovementRepository {
    state: Arc<Mutex<FakeMovementState>>,
}

impl FakeStockMovementRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(movements: Vec<StockMovement>) -> Self {
        let repository = Self::new();
        repository.state.lock().expect("lock").movements = movements;
        repository
    }

    pub fn stored(&self) -> Vec<StockMovement> {
        self.state.lock().expect("lock").movements.clone()
    }

    pub fn paged_calls(&self) -> Vec<(Uuid, Option<Uuid>, Option<MovementType>, i64, i64)> {
        self.state.lock().expect("lock").paged_calls.clone()
    }
}

impl StockMovementRepository for FakeStockMovementRepository {
    async fn save(&self, movement: &StockMovement) -> Result<StockMovement, StockError> {
        self.state.lock().expect("lock").movements.push(movement.clone());
        Ok(movement.clone())
    }

    async fn find_paged(
        &self,
        warehouse_id: Uuid,
        product_id: Option<Uuid>,
        movement_type: Option<MovementType>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<StockMovement>, i64), StockError> {
        let mut state = self.state.lock().expect("lock");
        state
            .paged_calls
            .push((warehouse_id, product_id, movement_type, page, size));
        let filtered: Vec<StockMovement> = state
            .movements
            .iter()
            .filter(|movement| movement.warehouse_id() == warehouse_id)
            .filter(|movement| product_id.is_none_or(|id| movement.product_id() == id))
            .filter(|movement| movement_type.is_none_or(|kind| movement.movement_type() == kind))
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page.max(0) * size.max(1)) as usize;
        let page_items = filtered.into_iter().skip(start).take(size.max(1) as usize).collect();
        Ok((page_items, total))
    }
}
