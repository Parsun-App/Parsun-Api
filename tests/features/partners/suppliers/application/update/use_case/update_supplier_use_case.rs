use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::suppliers::application::dto::request::address_request::AddressRequest;
use app::features::partners::suppliers::application::dto::request::email_request::EmailRequest;
use app::features::partners::suppliers::application::dto::request::phone_request::PhoneRequest;
use app::features::partners::suppliers::application::update::request::update_supplier_request::UpdateSupplierRequest;
use app::features::partners::suppliers::application::update::use_case::update_supplier_use_case::UpdateSupplierUseCase;
use app::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use app::features::partners::suppliers::domain::repository::supplier_repository::{
    SupplierFilters, SupplierRepository,
};
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Clone)]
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
        let mut items = self.suppliers.lock().expect("lock");
        match items.iter_mut().find(|s| s.id == supplier.id) {
            Some(stored) => *stored = supplier.clone(),
            None => items.push(supplier.clone()),
        }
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
        _filters: &SupplierFilters,
        _page: i64,
        _size: i64,
        _order: &str,
    ) -> Result<(Vec<Supplier>, i64), SupplierError> {
        Ok((Vec::new(), 0))
    }
}

fn supplier() -> Supplier {
    Supplier::create(1, "Supplier Corp", "JURIDICO", "J-12345678-9", "Supplier").expect("supplier")
}

fn request() -> UpdateSupplierRequest {
    UpdateSupplierRequest {
        legal_name: Some("Updated Corp".into()),
        kind: Some("NATURAL".into()),
        rif: Some("V-12345678-9".into()),
        alias: Some("Updated".into()),
        credit_days: Some(15),
        credit_limit: Some(Decimal::from(200i64)),
        active: Some(false),
        notes: Some("updated".into()),
        emails: Some(vec![EmailRequest {
            email: Some("new@example.com".into()),
        }]),
        phones: Some(vec![PhoneRequest {
            phone: Some("999".into()),
        }]),
        addresses: Some(vec![AddressRequest {
            address: Some("New Street".into()),
            billing: Some(true),
            active: Some(true),
        }]),
    }
}

#[tokio::test]
async fn updates_supplier_and_tracks_purchases() {
    let original = supplier();
    let id = original.id;
    let repo = FakeSuppliers::with(vec![original]);
    let use_case = UpdateSupplierUseCase::new(repo.clone());

    let response = use_case.execute(id, request()).await.expect("updated");
    assert_eq!(response.legal_name, "Updated Corp");
    assert_eq!(response.kind, "NATURAL");
    assert_eq!(response.credit_days, 15);
    assert!(!response.active);
    assert_eq!(response.emails.len(), 1);
    assert_eq!(response.addresses[0].address, "New Street");
    assert!(response.deletable);

    repo.mark_purchases(id);
    let response = use_case.execute(id, request()).await.expect("updated");
    assert!(!response.deletable);
}

#[tokio::test]
async fn rejects_missing_supplier_and_invalid_lists() {
    let use_case = UpdateSupplierUseCase::new(FakeSuppliers::with(Vec::new()));
    assert!(matches!(
        use_case.execute(Uuid::new_v4(), request()).await,
        Err(SupplierError::NotFound(_))
    ));

    let original = supplier();
    let id = original.id;
    let use_case = UpdateSupplierUseCase::new(FakeSuppliers::with(vec![original]));
    let mut req = request();
    req.emails = Some(Vec::new());
    assert!(matches!(
        use_case.execute(id, req).await,
        Err(SupplierError::Validation(_))
    ));

    let mut req = request();
    req.addresses = None;
    assert!(matches!(
        use_case.execute(id, req).await,
        Err(SupplierError::Validation(_))
    ));

    let mut req = request();
    req.active = None;
    assert!(matches!(
        use_case.execute(id, req).await,
        Err(SupplierError::Validation(_))
    ));
}
