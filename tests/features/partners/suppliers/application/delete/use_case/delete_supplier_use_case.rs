use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::suppliers::application::delete::use_case::delete_supplier_use_case::DeleteSupplierUseCase;
use app::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use app::features::partners::suppliers::domain::repository::supplier_repository::{
    SupplierFilters, SupplierRepository,
};
use uuid::Uuid;

#[derive(Default, Clone)]
struct FakeSuppliers {
    suppliers: Arc<Mutex<Vec<Supplier>>>,
    with_purchases: Arc<Mutex<HashSet<Uuid>>>,
}

impl FakeSuppliers {
    fn with(suppliers: Vec<Supplier>) -> Self {
        Self {
            suppliers: Arc::new(Mutex::new(suppliers)),
            with_purchases: Arc::default(),
        }
    }
    fn mark_purchases(&self, id: Uuid) {
        self.with_purchases.lock().expect("lock").insert(id);
    }
}

impl SupplierRepository for FakeSuppliers {
    async fn next_code(&self) -> Result<i64, SupplierError> {
        Ok(1)
    }
    async fn save(&self, supplier: &Supplier) -> Result<Supplier, SupplierError> {
        Ok(supplier.clone())
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Supplier>, SupplierError> {
        Ok(self
            .suppliers
            .lock()
            .expect("lock")
            .iter()
            .find(|s| s.id == id)
            .cloned())
    }
    async fn exists_by_id(&self, id: Uuid) -> Result<bool, SupplierError> {
        Ok(self.suppliers.lock().expect("lock").iter().any(|s| s.id == id))
    }
    async fn delete(&self, id: Uuid) -> Result<(), SupplierError> {
        self.suppliers.lock().expect("lock").retain(|s| s.id != id);
        Ok(())
    }
    async fn has_purchases(&self, id: Uuid) -> Result<bool, SupplierError> {
        Ok(self.with_purchases.lock().expect("lock").contains(&id))
    }
    async fn ids_with_purchases(&self, _ids: &[Uuid]) -> Result<HashSet<Uuid>, SupplierError> {
        Ok(HashSet::new())
    }
    async fn list(
        &self,
        _filters: &SupplierFilters,
        _page: i64,
        _size: i64,
        _order: &str,
    ) -> Result<(Vec<Supplier>, i64), SupplierError> {
        Ok((Vec::new(), 0))
    }
}

#[tokio::test]
async fn deletes_supplier_without_purchases() {
    let supplier = Supplier::create(1, "Supplier", "JURIDICO", "J-12345678-9", "Supplier").expect("supplier");
    let id = supplier.id;
    let repo = FakeSuppliers::with(vec![supplier]);
    let use_case = DeleteSupplierUseCase::new(repo.clone());
    use_case.execute(id).await.expect("deleted");
    assert!(repo.find_by_id(id).await.expect("query").is_none());
}

#[tokio::test]
async fn rejects_missing_supplier_and_purchases() {
    let use_case = DeleteSupplierUseCase::new(FakeSuppliers::default());
    assert!(matches!(
        use_case.execute(Uuid::new_v4()).await,
        Err(SupplierError::NotFound(_))
    ));

    let supplier = Supplier::create(1, "Supplier", "JURIDICO", "J-12345678-9", "Supplier").expect("supplier");
    let id = supplier.id;
    let repo = FakeSuppliers::with(vec![supplier]);
    repo.mark_purchases(id);
    let use_case = DeleteSupplierUseCase::new(repo);
    assert!(matches!(
        use_case.execute(id).await,
        Err(SupplierError::HasAssociatedRecords(_))
    ));
}
