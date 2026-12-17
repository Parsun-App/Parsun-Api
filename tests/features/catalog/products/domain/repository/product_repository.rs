use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use app::features::catalog::products::domain::entity::product::Product;
use app::features::catalog::products::domain::exceptions::ProductError;
use app::features::catalog::products::domain::repository::{
    ProductListFilters, ProductListRow, ProductOrderFilters, ProductRepository, StockRecord,
};
use uuid::Uuid;

#[derive(Default)]
struct FakeState {
    products: Vec<Product>,
    deleted: Vec<Uuid>,
    deleted_component_references: Vec<Uuid>,
    codes_generated: i64,
    list_calls: Vec<ProductListFilters>,
    order_calls: Vec<ProductOrderFilters>,
}

#[derive(Clone, Default)]
pub struct FakeProductRepository {
    state: Arc<Mutex<FakeState>>,
    categories: Arc<Mutex<HashMap<Uuid, String>>>,
    price_types: Arc<Mutex<HashMap<Uuid, String>>>,
    references: Arc<Mutex<HashSet<Uuid>>>,
    external_references: Arc<Mutex<HashSet<Uuid>>>,
    low_stock: Arc<Mutex<HashSet<Uuid>>>,
    stocks: Arc<Mutex<HashMap<Uuid, Vec<StockRecord>>>>,
    customer_price_types: Arc<Mutex<HashMap<Uuid, Option<Uuid>>>>,
    accessible_warehouses: Arc<Mutex<HashMap<Uuid, HashSet<Uuid>>>>,
    available_products: Arc<Mutex<HashSet<Uuid>>>,
    units_enabled: Arc<Mutex<bool>>,
    sell_by_lot_enabled: Arc<Mutex<bool>>,
    enabled_units: Arc<Mutex<HashSet<String>>>,
}

impl FakeProductRepository {
    pub fn new() -> Self {
        let mut units = HashSet::new();
        for unit in ["UNIT", "KG", "G", "L", "ML", "M", "CM", "M2"] {
            units.insert(unit.to_owned());
        }
        Self {
            units_enabled: Arc::new(Mutex::new(true)),
            sell_by_lot_enabled: Arc::new(Mutex::new(true)),
            enabled_units: Arc::new(Mutex::new(units)),
            ..Self::default()
        }
    }

    pub fn with_product(product: Product) -> Self {
        let repository = Self::new();
        repository.add_product(product);
        repository
    }

    pub fn with_products(products: Vec<Product>) -> Self {
        let repository = Self::new();
        for product in products {
            repository.add_product(product);
        }
        repository
    }

    pub fn add_product(&self, product: Product) {
        self.state.lock().expect("lock").products.push(product);
    }

    pub fn add_category(&self, id: Uuid, name: &str) {
        self.categories.lock().expect("lock").insert(id, name.to_owned());
    }

    pub fn add_price_type(&self, id: Uuid, name: &str) {
        self.price_types.lock().expect("lock").insert(id, name.to_owned());
    }

    pub fn mark_reference(&self, id: Uuid) {
        self.references.lock().expect("lock").insert(id);
    }

    pub fn mark_external_reference(&self, id: Uuid) {
        self.external_references.lock().expect("lock").insert(id);
    }

    pub fn mark_low_stock(&self, id: Uuid) {
        self.low_stock.lock().expect("lock").insert(id);
    }

    pub fn set_stock(&self, product_id: Uuid, records: Vec<StockRecord>) {
        self.stocks.lock().expect("lock").insert(product_id, records);
    }

    pub fn set_customer_price_type(&self, customer_id: Uuid, price_type_id: Option<Uuid>) {
        self.customer_price_types
            .lock()
            .expect("lock")
            .insert(customer_id, price_type_id);
    }

    pub fn set_accessible_warehouses(&self, customer_id: Uuid, warehouses: HashSet<Uuid>) {
        self.accessible_warehouses
            .lock()
            .expect("lock")
            .insert(customer_id, warehouses);
    }

    pub fn set_available_products(&self, products: HashSet<Uuid>) {
        *self.available_products.lock().expect("lock") = products;
    }

    pub fn set_units_enabled(&self, enabled: bool) {
        *self.units_enabled.lock().expect("lock") = enabled;
    }

    pub fn set_sell_by_lot_enabled(&self, enabled: bool) {
        *self.sell_by_lot_enabled.lock().expect("lock") = enabled;
    }

    pub fn disable_unit(&self, unit: &str) {
        self.enabled_units.lock().expect("lock").remove(&unit.to_uppercase());
    }

    pub fn stored(&self) -> Vec<Product> {
        self.state.lock().expect("lock").products.clone()
    }

    pub fn deleted(&self) -> Vec<Uuid> {
        self.state.lock().expect("lock").deleted.clone()
    }

    pub fn deleted_component_references(&self) -> Vec<Uuid> {
        self.state.lock().expect("lock").deleted_component_references.clone()
    }

    pub fn list_calls(&self) -> Vec<ProductListFilters> {
        self.state.lock().expect("lock").list_calls.clone()
    }

    pub fn order_calls(&self) -> Vec<ProductOrderFilters> {
        self.state.lock().expect("lock").order_calls.clone()
    }
}

impl ProductRepository for FakeProductRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, ProductError> {
        Ok(self
            .state
            .lock()
            .expect("lock")
            .products
            .iter()
            .find(|product| product.id() == id)
            .cloned())
    }

    async fn insert(&self, product: &Product) -> Result<Product, ProductError> {
        self.add_product(product.clone());
        Ok(product.clone())
    }

    async fn update(&self, product: &Product) -> Result<Product, ProductError> {
        let mut state = self.state.lock().expect("lock");
        match state.products.iter_mut().find(|stored| stored.id() == product.id()) {
            Some(stored) => {
                *stored = product.clone();
                Ok(product.clone())
            }
            None => Err(ProductError::NotFound(product.id())),
        }
    }

    async fn delete(&self, id: Uuid) -> Result<(), ProductError> {
        let mut state = self.state.lock().expect("lock");
        if self.references.lock().expect("lock").contains(&id) {
            return Err(ProductError::HasAssociatedRecords(id));
        }
        state.products.retain(|product| product.id() != id);
        state.deleted.push(id);
        Ok(())
    }

    async fn exists_by_code(&self, code: &str, exclude: Option<Uuid>) -> Result<bool, ProductError> {
        Ok(self
            .state
            .lock()
            .expect("lock")
            .products
            .iter()
            .any(|product| product.code().eq_ignore_ascii_case(code) && Some(product.id()) != exclude))
    }

    async fn generate_next_code(&self) -> Result<String, ProductError> {
        let mut state = self.state.lock().expect("lock");
        state.codes_generated += 1;
        Ok(format!("PRD-{:05}", state.codes_generated))
    }

    async fn delete_component_references_by_product_id(&self, product_id: Uuid) -> Result<(), ProductError> {
        self.state
            .lock()
            .expect("lock")
            .deleted_component_references
            .push(product_id);
        Ok(())
    }

    async fn find_ids_with_references(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError> {
        let references = self.references.lock().expect("lock");
        Ok(ids.iter().copied().filter(|id| references.contains(id)).collect())
    }

    async fn find_external_reference_ids(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError> {
        let references = self.external_references.lock().expect("lock");
        Ok(ids.iter().copied().filter(|id| references.contains(id)).collect())
    }

    async fn list_with_filters(&self, filters: ProductListFilters) -> Result<(Vec<ProductListRow>, i64), ProductError> {
        let state_products = self.state.lock().expect("lock").products.clone();
        self.state.lock().expect("lock").list_calls.push(filters.clone());
        let filtered: Vec<ProductListRow> = state_products
            .into_iter()
            .filter(|product| {
                filters.search.as_ref().is_none_or(|term| {
                    product.name().to_lowercase().contains(&term.to_lowercase())
                        || product.code().to_lowercase().contains(&term.to_lowercase())
                })
            })
            .filter(|product| filters.category_id.is_none_or(|id| product.category_id() == id))
            .filter(|product| filters.active.is_none_or(|flag| product.active() == flag))
            .filter(|product| filters.composite.is_none_or(|flag| product.composite() == flag))
            .filter(|product| {
                filters
                    .low_stock_ids
                    .as_ref()
                    .is_none_or(|(ids, include)| ids.contains(&product.id()) == *include)
            })
            .map(|product| {
                let category = self
                    .categories
                    .lock()
                    .expect("lock")
                    .get(&product.category_id())
                    .cloned()
                    .unwrap_or_default();
                ProductListRow {
                    product,
                    category_name: category,
                }
            })
            .collect();
        let total = filtered.len() as i64;
        let size = filters.size.max(1) as usize;
        let start = (filters.page.max(0) as usize) * size;
        let content = filtered.into_iter().skip(start).take(size).collect::<Vec<_>>();
        let prices = self.state.lock().expect("lock").products.clone();
        let content = content
            .into_iter()
            .map(|row| {
                let product = prices
                    .iter()
                    .find(|product| product.id() == row.product.id())
                    .cloned()
                    .unwrap_or(row.product);
                ProductListRow {
                    product,
                    category_name: row.category_name,
                }
            })
            .collect();
        Ok((content, total))
    }

    async fn list_for_order(&self, filters: ProductOrderFilters) -> Result<(Vec<ProductListRow>, i64), ProductError> {
        let state_products = self.state.lock().expect("lock").products.clone();
        self.state.lock().expect("lock").order_calls.push(filters.clone());
        let filtered: Vec<ProductListRow> = state_products
            .into_iter()
            .filter(|product| product.active())
            .filter(|product| {
                filters.search.as_ref().is_none_or(|term| {
                    product.name().to_lowercase().contains(&term.to_lowercase())
                        || product.code().to_lowercase().contains(&term.to_lowercase())
                })
            })
            .filter(|product| filters.category_id.is_none_or(|id| product.category_id() == id))
            .filter(|product| filters.composite.is_none_or(|flag| product.composite() == flag))
            .filter(|product| {
                filters
                    .product_ids_filter
                    .as_ref()
                    .is_none_or(|(ids, include)| ids.contains(&product.id()) == *include)
            })
            .map(|product| {
                let category = self
                    .categories
                    .lock()
                    .expect("lock")
                    .get(&product.category_id())
                    .cloned()
                    .unwrap_or_default();
                ProductListRow {
                    product,
                    category_name: category,
                }
            })
            .collect();
        let total = filtered.len() as i64;
        let size = filters.size.max(1) as usize;
        let start = (filters.page.max(0) as usize) * size;
        let content = filtered.into_iter().skip(start).take(size).collect();
        Ok((content, total))
    }

    async fn find_low_stock_product_ids(&self) -> Result<HashSet<Uuid>, ProductError> {
        Ok(self.low_stock.lock().expect("lock").clone())
    }

    async fn find_low_stock_ids_for_products(&self, product_ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError> {
        let low_stock = self.low_stock.lock().expect("lock");
        Ok(product_ids
            .iter()
            .copied()
            .filter(|id| low_stock.contains(id))
            .collect())
    }

    async fn find_stock_by_product_id(&self, product_id: Uuid) -> Result<Vec<StockRecord>, ProductError> {
        Ok(self
            .stocks
            .lock()
            .expect("lock")
            .get(&product_id)
            .cloned()
            .unwrap_or_default())
    }

    async fn find_customer_price_type(&self, customer_id: Uuid) -> Result<Option<Uuid>, ProductError> {
        match self.customer_price_types.lock().expect("lock").get(&customer_id) {
            Some(value) => Ok(*value),
            None => Err(ProductError::CustomerNotFound(format!(
                "Cliente no encontrado: {customer_id}"
            ))),
        }
    }

    async fn accessible_warehouse_ids(&self, customer_id: Uuid) -> Result<HashSet<Uuid>, ProductError> {
        Ok(self
            .accessible_warehouses
            .lock()
            .expect("lock")
            .get(&customer_id)
            .cloned()
            .unwrap_or_default())
    }

    async fn available_product_ids(&self, _warehouse_ids: &HashSet<Uuid>) -> Result<HashSet<Uuid>, ProductError> {
        Ok(self.available_products.lock().expect("lock").clone())
    }

    async fn category_name(&self, id: Uuid) -> Result<Option<String>, ProductError> {
        Ok(self.categories.lock().expect("lock").get(&id).cloned())
    }

    async fn require_category(&self, id: Uuid) -> Result<String, ProductError> {
        self.category_name(id).await?.ok_or(ProductError::CategoryNotFound(id))
    }

    async fn price_type_name(&self, id: Uuid) -> Result<Option<String>, ProductError> {
        Ok(self.price_types.lock().expect("lock").get(&id).cloned())
    }

    async fn require_price_type(&self, id: Uuid) -> Result<(), ProductError> {
        if self.price_types.lock().expect("lock").contains_key(&id) {
            Ok(())
        } else {
            Err(ProductError::PriceTypeNotFound(id))
        }
    }

    async fn existing_price_type_ids(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError> {
        let price_types = self.price_types.lock().expect("lock");
        Ok(ids.iter().copied().filter(|id| price_types.contains_key(id)).collect())
    }

    async fn company_units_enabled(&self) -> Result<bool, ProductError> {
        Ok(*self.units_enabled.lock().expect("lock"))
    }

    async fn company_sell_by_lot_enabled(&self) -> Result<bool, ProductError> {
        Ok(*self.sell_by_lot_enabled.lock().expect("lock"))
    }

    async fn is_unit_enabled(&self, unit: &str) -> Result<bool, ProductError> {
        Ok(self.enabled_units.lock().expect("lock").contains(&unit.to_uppercase()))
    }
}
