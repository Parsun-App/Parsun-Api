use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::suppliers::application::queries::use_case::list_suppliers_use_case::{
    ListSuppliersCommand, ListSuppliersUseCase,
};
use app::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use app::features::partners::suppliers::domain::repository::supplier_repository::{
    SupplierFilters, SupplierRepository,
};
use uuid::Uuid;

#[derive(Debug, Clone, Default)]
struct ListCall {
    filters: SupplierFilters,
    page: i64,
    size: i64,
    order: String,
}

#[derive(Clone, Default)]
struct FakeSuppliers {
    suppliers: Arc<Mutex<Vec<Supplier>>>,
    with_purchases: Arc<Mutex<HashSet<Uuid>>>,
    last_call: Arc<Mutex<Option<ListCall>>>,
}

impl FakeSuppliers {
    fn with(suppliers: Vec<Supplier>) -> Self {
        Self {
            suppliers: Arc::new(Mutex::new(suppliers)),
            ..Self::default()
        }
    }
    fn mark_purchases(&self, id: Uuid) {
        self.with_purchases.lock().expect("lock").insert(id);
    }
    fn last_call(&self) -> ListCall {
        self.last_call.lock().expect("lock").clone().expect("called")
    }
}

impl SupplierRepository for FakeSuppliers {
    async fn next_code(&self) -> Result<i64, SupplierError> {
        Ok(1)
    }
    async fn save(&self, supplier: &Supplier) -> Result<Supplier, SupplierError> {
        Ok(supplier.clone())
    }
    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Supplier>, SupplierError> {
        Ok(None)
    }
    async fn exists_by_id(&self, _id: Uuid) -> Result<bool, SupplierError> {
        Ok(false)
    }
    async fn delete(&self, _id: Uuid) -> Result<(), SupplierError> {
        Ok(())
    }
    async fn has_purchases(&self, id: Uuid) -> Result<bool, SupplierError> {
        Ok(self.with_purchases.lock().expect("lock").contains(&id))
    }
    async fn ids_with_purchases(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, SupplierError> {
        let marked = self.with_purchases.lock().expect("lock");
        Ok(ids.iter().copied().filter(|id| marked.contains(id)).collect())
    }
    async fn list(
        &self,
        filters: &SupplierFilters,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<Supplier>, i64), SupplierError> {
        *self.last_call.lock().expect("lock") = Some(ListCall {
            filters: filters.clone(),
            page,
            size,
            order: order.to_owned(),
        });
        let items = self.suppliers.lock().expect("lock").clone();
        let filtered: Vec<Supplier> = items
            .into_iter()
            .filter(|s| filters.active.is_none_or(|active| s.active == active))
            .filter(|s| filters.kind.as_ref().is_none_or(|kind| s.kind.as_str() == kind))
            .filter(|s| {
                filters
                    .search
                    .as_ref()
                    .is_none_or(|term| s.legal_name.to_lowercase().contains(&term.to_lowercase()))
            })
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

fn supplier(code: i64, name: &str) -> Supplier {
    Supplier::create(code, name, "JURIDICO", &format!("J-{code:08}-9"), "Alias").expect("supplier")
}

fn command() -> ListSuppliersCommand {
    ListSuppliersCommand {
        search: None,
        kind: None,
        active: None,
        page: 0,
        size: 10,
        order_by: None,
        order_dir: None,
        action: None,
    }
}

#[tokio::test]
async fn validates_pagination() {
    let use_case = ListSuppliersUseCase::new(FakeSuppliers::default());
    let mut cmd = command();
    cmd.page = -1;
    assert!(matches!(use_case.execute(cmd).await, Err(SupplierError::Validation(_))));
    let mut cmd = command();
    cmd.size = 0;
    assert!(matches!(use_case.execute(cmd).await, Err(SupplierError::Validation(_))));
}

#[tokio::test]
async fn normalizes_filters_and_orders() {
    let repo = FakeSuppliers::with(vec![supplier(1, "Alpha Supplier"), supplier(2, "Beta Supplier")]);
    let use_case = ListSuppliersUseCase::new(repo.clone());
    let mut cmd = command();
    cmd.search = Some("  Alpha  ".into());
    cmd.order_by = Some("alias".into());
    cmd.order_dir = Some("desc".into());
    let response = use_case.execute(cmd).await.expect("listed");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].legal_name, "Alpha Supplier");
    let call = repo.last_call();
    assert_eq!(call.filters.search.as_deref(), Some("Alpha"));
    assert_eq!(call.order, "s.alias DESC");
}

#[tokio::test]
async fn action_delete_excludes_suppliers_with_purchases() {
    let first = supplier(1, "Deletable Supplier");
    let second = supplier(2, "Purchased Supplier");
    let second_id = second.id;
    let repo = FakeSuppliers::with(vec![first, second]);
    repo.mark_purchases(second_id);
    let use_case = ListSuppliersUseCase::new(repo);
    let mut cmd = command();
    cmd.action = Some("DELETE".into());
    let response = use_case.execute(cmd).await.expect("listed");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content.len(), 1);
    assert_eq!(response.content[0].legal_name, "Deletable Supplier");
}
