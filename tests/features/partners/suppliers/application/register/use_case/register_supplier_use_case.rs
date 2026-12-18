use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::suppliers::application::dto::request::address_request::AddressRequest;
use app::features::partners::suppliers::application::dto::request::email_request::EmailRequest;
use app::features::partners::suppliers::application::dto::request::phone_request::PhoneRequest;
use app::features::partners::suppliers::application::register::request::create_supplier_request::CreateSupplierRequest;
use app::features::partners::suppliers::application::register::use_case::register_supplier_use_case::RegisterSupplierUseCase;
use app::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use app::features::partners::suppliers::domain::repository::supplier_repository::{
    SupplierFilters, SupplierRepository,
};
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Default, Clone)]
struct FakeSuppliers {
    suppliers: Arc<Mutex<Vec<Supplier>>>,
}

impl FakeSuppliers {
    fn stored(&self) -> Vec<Supplier> {
        self.suppliers.lock().expect("lock").clone()
    }
}

impl SupplierRepository for FakeSuppliers {
    async fn next_code(&self) -> Result<i64, SupplierError> {
        Ok(self
            .suppliers
            .lock()
            .expect("lock")
            .iter()
            .map(|s| s.code)
            .max()
            .unwrap_or(0)
            + 1)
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
    async fn delete(&self, id: Uuid) -> Result<(), SupplierError> {
        self.suppliers.lock().expect("lock").retain(|s| s.id != id);
        Ok(())
    }
    async fn has_purchases(&self, _id: Uuid) -> Result<bool, SupplierError> {
        Ok(false)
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

fn request() -> CreateSupplierRequest {
    CreateSupplierRequest {
        legal_name: Some("Supplier Corp".into()),
        kind: Some("JURIDICO".into()),
        rif: Some("J-12345678-9".into()),
        alias: Some("Supplier".into()),
        credit_days: Some(30),
        credit_limit: Some(Decimal::from(100i64)),
        notes: Some("notes".into()),
        emails: Some(vec![EmailRequest {
            email: Some("A@B.com".into()),
        }]),
        phones: Some(vec![PhoneRequest {
            phone: Some(" 123 ".into()),
        }]),
        addresses: Some(vec![AddressRequest {
            address: Some("Street 1".into()),
            billing: Some(true),
            active: Some(true),
        }]),
    }
}

#[tokio::test]
async fn creates_supplier_with_contacts_and_credit() {
    let repo = FakeSuppliers::default();
    let use_case = RegisterSupplierUseCase::new(repo.clone());
    let response = use_case.execute(request()).await.expect("created");
    assert_eq!(response.code, 1);
    assert_eq!(response.legal_name, "Supplier Corp");
    assert_eq!(response.alias, "Supplier");
    assert_eq!(response.kind, "JURIDICO");
    assert_eq!(response.credit_days, 30);
    let stored = &repo.stored()[0];
    assert_eq!(stored.emails[0].email, "a@b.com");
    assert_eq!(stored.phones[0].phone, "123");
    assert_eq!(stored.addresses[0].address, "Street 1");
    assert_eq!(stored.notes.as_deref(), Some("notes"));
}

#[tokio::test]
async fn rejects_missing_required_fields_and_lists() {
    let use_case = RegisterSupplierUseCase::new(FakeSuppliers::default());
    for mutate in [
        (|r: &mut CreateSupplierRequest| r.legal_name = Some(" ".into())) as fn(&mut CreateSupplierRequest),
        |r| r.emails = None,
        |r| r.phones = None,
        |r| r.addresses = None,
        |r| r.addresses = Some(Vec::new()),
    ] {
        let mut req = request();
        mutate(&mut req);
        assert!(matches!(use_case.execute(req).await, Err(SupplierError::Validation(_))));
    }
}

#[tokio::test]
async fn rejects_invalid_supplier_values() {
    let use_case = RegisterSupplierUseCase::new(FakeSuppliers::default());

    let mut req = request();
    req.emails = Some(vec![EmailRequest {
        email: Some("bad".into()),
    }]);
    assert!(matches!(use_case.execute(req).await, Err(SupplierError::Validation(_))));

    let mut req = request();
    req.credit_days = Some(999);
    assert!(matches!(use_case.execute(req).await, Err(SupplierError::Validation(_))));

    let mut req = request();
    req.rif = Some("BAD".into());
    assert!(matches!(use_case.execute(req).await, Err(SupplierError::Validation(_))));
}
