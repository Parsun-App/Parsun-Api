use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::application::dto::request::address_request::AddressRequest;
use app::features::partners::customers::profile::application::dto::request::email_request::EmailRequest;
use app::features::partners::customers::profile::application::update::request::update_customer_request::UpdateCustomerRequest;
use app::features::partners::customers::profile::application::update::use_case::update_customer_use_case::UpdateCustomerUseCase;
use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use app::features::partners::customers::profile::domain::repository::customer_repository::{
    CustomerFilters, CustomerRepository,
};
use laravel::numeric::Decimal;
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
    fn mark_associated(&self, id: Uuid) {
        self.associated.lock().expect("lock").insert(id);
    }
    fn stored(&self) -> Vec<Customer> {
        self.customers.lock().expect("lock").clone()
    }
}

impl CustomerRepository for FakeCustomers {
    async fn next_code(&self) -> Result<i64, CustomerError> {
        Ok(1)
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
        Ok((Vec::new(), 0))
    }
    async fn delete(&self, id: Uuid) -> Result<(), CustomerError> {
        self.customers.lock().expect("lock").retain(|c| c.id != id);
        Ok(())
    }
}

fn customer(rif: &str) -> Customer {
    Customer::create(1, "Acme Corp", "BUSINESS", rif, "Acme", 0, Decimal::from(0i64)).expect("customer")
}

fn request(rif: &str) -> UpdateCustomerRequest {
    UpdateCustomerRequest {
        legal_name: Some("Updated Corp".into()),
        kind: Some("GOVERNMENT".into()),
        rif: Some(rif.into()),
        alias: Some("Updated".into()),
        credit_days: Some(15),
        credit_limit: Some(Decimal::from(200i64)),
        active: Some(false),
        portal_access: Some(false),
        emails: Some(vec![EmailRequest {
            email: Some("new@example.com".into()),
        }]),
        phones: Some(vec![
            app::features::partners::customers::profile::application::dto::request::phone_request::PhoneRequest {
                phone: Some("999".into()),
            },
        ]),
        addresses: Some(vec![AddressRequest {
            address: Some("New Street".into()),
            billing: Some(true),
            active: Some(true),
        }]),
        notes: Some("updated".into()),
        price_type_id: None,
    }
}

#[tokio::test]
async fn updates_customer_fields_and_contacts() {
    let original = customer("J-12345678-9");
    let id = original.id;
    let repo = FakeCustomers::with(vec![original]);
    let use_case = UpdateCustomerUseCase::new(repo.clone());

    let response = use_case.execute(id, request("J-12345678-9")).await.expect("updated");
    assert_eq!(response.legal_name, "Updated Corp");
    assert_eq!(response.kind, "GOVERNMENT");
    assert_eq!(response.credit_days, 15);
    assert!(!response.active);
    assert_eq!(response.emails.len(), 1);
    assert_eq!(response.phones.len(), 1);
    assert_eq!(response.addresses[0].address, "New Street");
    assert!(response.deletable);

    repo.mark_associated(id);
    let detail = use_case.execute(id, request("J-12345678-9")).await.expect("updated");
    assert!(!detail.deletable);
    assert_eq!(repo.stored()[0].alias, "Updated");
}

#[tokio::test]
async fn returns_not_found_and_duplicate_rif() {
    let repo = FakeCustomers::default();
    let use_case = UpdateCustomerUseCase::new(repo);
    let missing = Uuid::new_v4();
    assert!(matches!(
        use_case.execute(missing, request("J-12345678-9")).await,
        Err(CustomerError::NotFound(_))
    ));

    let first = customer("J-11111111-1");
    let second = customer("J-22222222-2");
    let second_id = second.id;
    let repo = FakeCustomers::with(vec![first, second]);
    let use_case = UpdateCustomerUseCase::new(repo);
    assert!(matches!(
        use_case.execute(second_id, request("J-11111111-1")).await,
        Err(CustomerError::DuplicateRif(_))
    ));
}

#[tokio::test]
async fn validates_required_fields_and_addresses() {
    let original = customer("J-12345678-9");
    let id = original.id;
    let use_case = UpdateCustomerUseCase::new(FakeCustomers::with(vec![original]));

    let mut req = request("J-12345678-9");
    req.addresses = Some(Vec::new());
    assert!(matches!(
        use_case.execute(id, req).await,
        Err(CustomerError::Validation(_))
    ));

    let mut req = request("J-12345678-9");
    req.active = None;
    assert!(matches!(
        use_case.execute(id, req).await,
        Err(CustomerError::Validation(_))
    ));

    let mut req = request("J-12345678-9");
    req.credit_days = Some(999);
    assert!(matches!(
        use_case.execute(id, req).await,
        Err(CustomerError::Validation(_))
    ));
}

#[tokio::test]
async fn enables_portal_access_with_existing_or_new_password() {
    let mut original = customer("J-12345678-9");
    original.enable_portal_access("existing-hash").expect("enable");
    let id = original.id;
    let use_case = UpdateCustomerUseCase::new(FakeCustomers::with(vec![original]));
    let mut req = request("J-12345678-9");
    req.portal_access = Some(true);
    let response = use_case.execute(id, req).await.expect("updated");
    assert!(response.portal_access);
}
