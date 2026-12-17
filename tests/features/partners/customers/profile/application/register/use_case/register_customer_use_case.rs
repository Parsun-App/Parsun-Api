use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::application::dto::request::address_request::AddressRequest;
use app::features::partners::customers::profile::application::dto::request::email_request::EmailRequest;
use app::features::partners::customers::profile::application::dto::request::phone_request::PhoneRequest;
use app::features::partners::customers::profile::application::register::request::create_customer_request::CreateCustomerRequest;
use app::features::partners::customers::profile::application::register::use_case::register_customer_use_case::RegisterCustomerUseCase;
use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use app::features::partners::customers::profile::domain::repository::customer_repository::{CustomerFilters, CustomerRepository};
use app::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use app::features::partners::customers::warehouse_access::application::ports::r#out::model::warehouse_snapshot::WarehouseSnapshot;
use app::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use app::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

#[derive(Default, Clone)]
struct FakeCustomers {
    customers: Arc<Mutex<Vec<Customer>>>,
    associated: Arc<Mutex<HashSet<Uuid>>>,
}

impl FakeCustomers {
    fn with(customers: Vec<Customer>) -> Self {
        Self {
            customers: Arc::new(Mutex::new(customers)),
            associated: Arc::default(),
        }
    }

    fn stored(&self) -> Vec<Customer> {
        self.customers.lock().expect("lock").clone()
    }
}

impl CustomerRepository for FakeCustomers {
    async fn next_code(&self) -> Result<i64, CustomerError> {
        Ok(self
            .customers
            .lock()
            .expect("lock")
            .iter()
            .map(|c| c.code)
            .max()
            .unwrap_or(0)
            + 1)
    }
    async fn exists_by_rif(&self, rif: &str) -> Result<bool, CustomerError> {
        Ok(self.customers.lock().expect("lock").iter().any(|c| c.rif == rif))
    }
    async fn exists_by_rif_excluding(&self, rif: &str, exclude: Uuid) -> Result<bool, CustomerError> {
        Ok(self
            .customers
            .lock()
            .expect("lock")
            .iter()
            .any(|c| c.rif == rif && c.id != exclude))
    }
    async fn save(&self, customer: &Customer) -> Result<Customer, CustomerError> {
        let mut items = self.customers.lock().expect("lock");
        match items.iter_mut().find(|c| c.id == customer.id) {
            Some(stored) => *stored = customer.clone(),
            None => items.push(customer.clone()),
        }
        Ok(customer.clone())
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Customer>, CustomerError> {
        Ok(self
            .customers
            .lock()
            .expect("lock")
            .iter()
            .find(|c| c.id == id)
            .cloned())
    }
    async fn exists_by_id(&self, id: Uuid) -> Result<bool, CustomerError> {
        Ok(self.customers.lock().expect("lock").iter().any(|c| c.id == id))
    }
    async fn has_associated_records(&self, id: Uuid) -> Result<bool, CustomerError> {
        Ok(self.associated.lock().expect("lock").contains(&id))
    }
    async fn ids_with_associated_records(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, CustomerError> {
        let associated = self.associated.lock().expect("lock");
        Ok(ids.iter().copied().filter(|id| associated.contains(id)).collect())
    }
    async fn list(
        &self,
        _filters: &CustomerFilters,
        _page: i64,
        _size: i64,
        _order: &str,
    ) -> Result<(Vec<Customer>, i64), CustomerError> {
        let items = self.customers.lock().expect("lock").clone();
        Ok((items.clone(), items.len() as i64))
    }
    async fn delete(&self, id: Uuid) -> Result<(), CustomerError> {
        self.customers.lock().expect("lock").retain(|c| c.id != id);
        Ok(())
    }
}

#[derive(Default, Clone)]
struct FakeWarehouses {
    access: Arc<Mutex<Vec<CustomerWarehouseAccess>>>,
    warehouses: Arc<Mutex<Vec<WarehouseSnapshot>>>,
}

impl FakeWarehouses {
    fn with_warehouses(ids: &[Uuid]) -> Self {
        let warehouses = ids
            .iter()
            .map(|id| WarehouseSnapshot {
                id: *id,
                name: format!("W-{id}"),
            })
            .collect();
        Self {
            access: Arc::default(),
            warehouses: Arc::new(Mutex::new(warehouses)),
        }
    }
    fn stored_access(&self) -> Vec<CustomerWarehouseAccess> {
        self.access.lock().expect("lock").clone()
    }
}

impl CustomerWarehouseAccessRepository for FakeWarehouses {
    async fn save(&self, access: &CustomerWarehouseAccess) -> Result<CustomerWarehouseAccess, WarehouseAccessError> {
        self.access.lock().expect("lock").push(access.clone());
        Ok(access.clone())
    }
    async fn find_by_customer_and_warehouse(
        &self,
        customer_id: Uuid,
        warehouse_id: Uuid,
    ) -> Result<Option<CustomerWarehouseAccess>, WarehouseAccessError> {
        Ok(self
            .access
            .lock()
            .expect("lock")
            .iter()
            .find(|a| a.customer_id == customer_id && a.warehouse_id == warehouse_id)
            .cloned())
    }
    async fn find_by_customer(&self, customer_id: Uuid) -> Result<Vec<CustomerWarehouseAccess>, WarehouseAccessError> {
        Ok(self
            .access
            .lock()
            .expect("lock")
            .iter()
            .filter(|a| a.customer_id == customer_id)
            .cloned()
            .collect())
    }
    async fn delete(&self, access: &CustomerWarehouseAccess) -> Result<(), WarehouseAccessError> {
        self.access.lock().expect("lock").retain(|a| a.id != access.id);
        Ok(())
    }
    async fn exists(&self, customer_id: Uuid, warehouse_id: Uuid) -> Result<bool, WarehouseAccessError> {
        Ok(self
            .access
            .lock()
            .expect("lock")
            .iter()
            .any(|a| a.customer_id == customer_id && a.warehouse_id == warehouse_id))
    }
    async fn find_warehouse(&self, warehouse_id: Uuid) -> Result<Option<WarehouseSnapshot>, WarehouseAccessError> {
        Ok(self
            .warehouses
            .lock()
            .expect("lock")
            .iter()
            .find(|w| w.id == warehouse_id)
            .cloned())
    }
}

fn address() -> AddressRequest {
    AddressRequest {
        address: Some("Street 1".into()),
        billing: Some(true),
        active: Some(true),
    }
}

fn request(warehouse_id: Uuid, rif: &str) -> CreateCustomerRequest {
    CreateCustomerRequest {
        legal_name: Some("Acme Corp".into()),
        kind: Some("BUSINESS".into()),
        rif: Some(rif.into()),
        alias: Some("Acme".into()),
        credit_days: Some(30),
        credit_limit: Some(Decimal::from(100i64)),
        active: Some(true),
        portal_access: Some(false),
        emails: Some(vec![EmailRequest {
            email: Some("A@B.com".into()),
        }]),
        phones: Some(vec![PhoneRequest {
            phone: Some(" 123 ".into()),
        }]),
        addresses: Some(vec![address()]),
        warehouse_ids: Some(vec![warehouse_id]),
        notes: Some("notes".into()),
        price_type_id: None,
    }
}

#[tokio::test]
async fn creates_customer_and_grants_warehouse_access() {
    let warehouses = FakeWarehouses::with_warehouses(&[Uuid::new_v4()]);
    let warehouse_id = warehouses.warehouses.lock().expect("lock")[0].id;
    let customers = FakeCustomers::default();
    let use_case = RegisterCustomerUseCase::new(customers.clone(), warehouses.clone());
    let granted_by = Uuid::new_v4();

    let response = use_case
        .execute(request(warehouse_id, "J-12345678-9"), granted_by)
        .await
        .expect("created");

    assert_eq!(response.code, 1);
    assert_eq!(response.legal_name, "Acme Corp");
    assert_eq!(response.emails[0].email, "a@b.com");
    assert_eq!(response.phones[0].phone, "123");
    assert_eq!(response.addresses.len(), 1);
    assert_eq!(response.notes.as_deref(), Some("notes"));
    assert_eq!(customers.stored().len(), 1);
    let access = warehouses.stored_access();
    assert_eq!(access.len(), 1);
    assert_eq!(access[0].warehouse_id, warehouse_id);
    assert_eq!(access[0].granted_by, granted_by);
}

#[tokio::test]
async fn rejects_duplicate_rif() {
    let existing = Customer::create(
        1,
        "Existing",
        "BUSINESS",
        "J-12345678-9",
        "Existing",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    let _ = existing;
    let customers = FakeCustomers::with(vec![existing]);
    let warehouses = FakeWarehouses::with_warehouses(&[Uuid::new_v4()]);
    let warehouse_id = warehouses.warehouses.lock().expect("lock")[0].id;
    let use_case = RegisterCustomerUseCase::new(customers, warehouses);

    let error = use_case
        .execute(request(warehouse_id, "J-12345678-9"), Uuid::new_v4())
        .await
        .expect_err("duplicate");
    assert!(matches!(error, CustomerError::DuplicateRif(rif) if rif == "J-12345678-9"));
}

#[tokio::test]
async fn rejects_missing_required_fields_and_lists() {
    let customers = FakeCustomers::default();
    let warehouses = FakeWarehouses::default();
    let use_case = RegisterCustomerUseCase::new(customers, warehouses);
    let mut req = request(Uuid::new_v4(), "J-12345678-9");
    req.legal_name = Some("  ".into());
    assert!(matches!(
        use_case.execute(req, Uuid::new_v4()).await,
        Err(CustomerError::Validation(_))
    ));

    let warehouses = FakeWarehouses::with_warehouses(&[Uuid::new_v4()]);
    let warehouse_id = warehouses.warehouses.lock().expect("lock")[0].id;
    let use_case = RegisterCustomerUseCase::new(FakeCustomers::default(), warehouses.clone());
    let mut req = request(warehouse_id, "J-12345678-9");
    req.addresses = Some(Vec::new());
    assert!(matches!(
        use_case.execute(req, Uuid::new_v4()).await,
        Err(CustomerError::Validation(_))
    ));

    let mut req = request(warehouse_id, "J-12345678-9");
    req.warehouse_ids = Some(Vec::new());
    assert!(matches!(
        use_case.execute(req, Uuid::new_v4()).await,
        Err(CustomerError::Validation(_))
    ));
}

#[tokio::test]
async fn rejects_missing_warehouse_and_invalid_email() {
    let customers = FakeCustomers::default();
    let warehouses = FakeWarehouses::default();
    let use_case = RegisterCustomerUseCase::new(customers, warehouses);
    let missing = Uuid::new_v4();
    let error = use_case
        .execute(request(missing, "J-12345678-9"), Uuid::new_v4())
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, CustomerError::WarehouseNotFound(id) if id == missing));

    let warehouses = FakeWarehouses::with_warehouses(&[Uuid::new_v4()]);
    let warehouse_id = warehouses.warehouses.lock().expect("lock")[0].id;
    let use_case = RegisterCustomerUseCase::new(FakeCustomers::default(), warehouses);
    let mut req = request(warehouse_id, "J-12345678-9");
    req.emails = Some(vec![EmailRequest {
        email: Some("bad".into()),
    }]);
    assert!(matches!(
        use_case.execute(req, Uuid::new_v4()).await,
        Err(CustomerError::Validation(_))
    ));
}

#[laravel::test]
async fn enables_portal_and_deactivates_when_requested(_app: Application) {
    let warehouses = FakeWarehouses::with_warehouses(&[Uuid::new_v4()]);
    let warehouse_id = warehouses.warehouses.lock().expect("lock")[0].id;
    let customers = FakeCustomers::default();
    let use_case = RegisterCustomerUseCase::new(customers.clone(), warehouses);
    let mut req = request(warehouse_id, "J-12345678-9");
    req.portal_access = Some(true);
    req.active = Some(false);

    let response = use_case.execute(req, Uuid::new_v4()).await.expect("created");
    assert!(response.portal_access);
    assert!(!response.active);
    let saved = &customers.stored()[0];
    assert!(saved.portal_access);
    assert!(saved.portal_password.is_some());
    assert!(!saved.active);
}
