use std::sync::{Arc, Mutex};

use app::features::catalog::categories::application::exceptions::CategoryError;
use app::features::catalog::categories::domain::{entity::Category, repository::CategoryRepository};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListCategoriesCall {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub delete_only: bool,
    pub page: i64,
    pub size: i64,
    pub order: String,
}

#[derive(Default, Clone)]
pub struct FakeCategoryRepository {
    categories: Arc<Mutex<Vec<Category>>>,
    active_products: Arc<Mutex<i64>>,
    last_call: Arc<Mutex<Option<ListCategoriesCall>>>,
}

impl FakeCategoryRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(categories: Vec<Category>) -> Self {
        Self {
            categories: Arc::new(Mutex::new(categories)),
            ..Self::default()
        }
    }

    pub fn with_active_products(self, count: i64) -> Self {
        *self.active_products.lock().expect("lock") = count;
        self
    }

    pub fn last_call(&self) -> Option<ListCategoriesCall> {
        self.last_call.lock().expect("lock").clone()
    }

    pub fn stored(&self) -> Vec<Category> {
        self.categories.lock().expect("lock").clone()
    }
}

impl CategoryRepository for FakeCategoryRepository {
    async fn exists_by_name(&self, name: &str) -> Result<bool, CategoryError> {
        Ok(self
            .categories
            .lock()
            .expect("lock")
            .iter()
            .any(|category| category.name().eq_ignore_ascii_case(name)))
    }

    async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, CategoryError> {
        Ok(self
            .categories
            .lock()
            .expect("lock")
            .iter()
            .any(|category| category.id() != exclude && category.name().eq_ignore_ascii_case(name)))
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, CategoryError> {
        Ok(self
            .categories
            .lock()
            .expect("lock")
            .iter()
            .find(|category| category.id() == id)
            .cloned())
    }

    async fn save(&self, category: &Category) -> Result<Category, CategoryError> {
        let mut categories = self.categories.lock().expect("lock");
        match categories.iter_mut().find(|stored| stored.id() == category.id()) {
            Some(stored) => *stored = category.clone(),
            None => categories.push(category.clone()),
        }
        Ok(category.clone())
    }

    async fn count_active_products(&self, _id: Uuid) -> Result<i64, CategoryError> {
        Ok(*self.active_products.lock().expect("lock"))
    }

    async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<(Category, bool)>, i64), CategoryError> {
        *self.last_call.lock().expect("lock") = Some(ListCategoriesCall {
            search: search.map(str::to_owned),
            active,
            delete_only,
            page,
            size,
            order: order.to_owned(),
        });
        let categories = self.categories.lock().expect("lock");
        let filtered: Vec<(Category, bool)> = categories
            .iter()
            .filter(|category| search.is_none_or(|term| category.name().to_lowercase().contains(&term.to_lowercase())))
            .filter(|category| active.is_none_or(|flag| category.active() == flag))
            .cloned()
            .map(|category| (category, true))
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
