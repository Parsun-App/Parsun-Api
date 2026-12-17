use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::domain::entity::warehouse_stock::WarehouseStock;
use app::features::inventory::warehouses::stock::domain::repository::warehouse_stock_repository::{
    WarehouseStockEntry, WarehouseStockRepository,
};
use uuid::Uuid;

#[derive(Clone)]
struct ProductInfo {
    code: String,
    name: String,
    composite: bool,
}

#[derive(Default)]
struct FakeStockState {
    stocks: Vec<WarehouseStock>,
    products: HashMap<Uuid, ProductInfo>,
    paged_calls: Vec<(Uuid, i64, i64)>,
}

#[derive(Clone, Default)]
pub struct FakeWarehouseStockRepository {
    state: Arc<Mutex<FakeStockState>>,
}

impl FakeWarehouseStockRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(stocks: Vec<WarehouseStock>) -> Self {
        let repository = Self::new();
        repository.state.lock().expect("lock").stocks = stocks;
        repository
    }

    pub fn set_product_info(&self, product_id: Uuid, code: &str, name: &str, composite: bool) {
        self.state.lock().expect("lock").products.insert(
            product_id,
            ProductInfo {
                code: code.to_owned(),
                name: name.to_owned(),
                composite,
            },
        );
    }

    pub fn stored(&self) -> Vec<WarehouseStock> {
        self.state.lock().expect("lock").stocks.clone()
    }

    pub fn paged_calls(&self) -> Vec<(Uuid, i64, i64)> {
        self.state.lock().expect("lock").paged_calls.clone()
    }
}

impl WarehouseStockRepository for FakeWarehouseStockRepository {
    async fn save(&self, stock: &WarehouseStock) -> Result<WarehouseStock, StockError> {
        let mut state = self.state.lock().expect("lock");
        match state.stocks.iter_mut().find(|stored| stored.id() == stock.id()) {
            Some(stored) => *stored = stock.clone(),
            None => state.stocks.push(stock.clone()),
        }
        Ok(stock.clone())
    }

    async fn exists_by_warehouse_id_and_product_id(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<bool, StockError> {
        Ok(self
            .state
            .lock()
            .expect("lock")
            .stocks
            .iter()
            .any(|stock| stock.warehouse_id() == warehouse_id && stock.product_id() == product_id))
    }

    async fn find_by_warehouse_id_and_product_id_for_update(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<Option<WarehouseStock>, StockError> {
        Ok(self
            .state
            .lock()
            .expect("lock")
            .stocks
            .iter()
            .find(|stock| stock.warehouse_id() == warehouse_id && stock.product_id() == product_id)
            .cloned())
    }

    async fn find_or_create_by_warehouse_id_and_product_id_for_update(
        &self,
        warehouse_id: Uuid,
        product_id: Uuid,
    ) -> Result<WarehouseStock, StockError> {
        let mut state = self.state.lock().expect("lock");
        if let Some(stock) = state
            .stocks
            .iter()
            .find(|stock| stock.warehouse_id() == warehouse_id && stock.product_id() == product_id)
        {
            return Ok(stock.clone());
        }
        let stock = WarehouseStock::create(warehouse_id, product_id);
        state.stocks.push(stock.clone());
        Ok(stock)
    }

    async fn find_by_warehouse_id_paged(
        &self,
        warehouse_id: Uuid,
        page: i64,
        size: i64,
    ) -> Result<(Vec<WarehouseStockEntry>, i64), StockError> {
        let mut state = self.state.lock().expect("lock");
        state.paged_calls.push((warehouse_id, page, size));
        let mut stocks: Vec<WarehouseStock> = state
            .stocks
            .iter()
            .filter(|stock| stock.warehouse_id() == warehouse_id)
            .cloned()
            .collect();
        stocks.sort_by_key(WarehouseStock::product_id);
        let total = stocks.len() as i64;
        let start = (page.max(0) * size.max(1)) as usize;
        let entries = stocks
            .into_iter()
            .skip(start)
            .take(size.max(1) as usize)
            .map(|stock| {
                let info = state.products.get(&stock.product_id());
                WarehouseStockEntry {
                    product_code: info.map(|value| value.code.clone()).unwrap_or_else(|| "UNKNOWN".into()),
                    product_name: info.map(|value| value.name.clone()).unwrap_or_else(|| "Unknown".into()),
                    composite: info.map(|value| value.composite).unwrap_or(false),
                    stock,
                }
            })
            .collect();
        Ok((entries, total))
    }
}
