use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::application::get::use_case::get_customer_use_case::GetCustomerUseCase;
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
}

impl CustomerRepository for FakeCustomers {
    async fn next_code(&self) -> Result<i64, CustomerError> {
        Ok(1)
    }
    async fn exists_by_rif(&self, _rif: &str) -> Result<bool, CustomerError> {
        Ok(false)
    }
    async fn exists_by_rif_excluding(&self, _rif: &str, _exclude: Uuid) -> Result<bool, CustomerError> {
        Ok(false)
    }
    async fn save(&self, customer: &Customer) -> Result<Customer, CustomerError> {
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
    async fn delete(&self, _id: Uuid) -> Result<(), CustomerError> {
        Ok(())
    }
}

#[tokio::test]
async fn returns_customer_detail_with_deletable_flag() {
    let customer = Customer::create(
        1,
        "Acme Corp",
        "BUSINESS",
        "J-12345678-9",
        "Acme",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    let id = customer.id;
    let repo = FakeCustomers::with(vec![customer]);
    let use_case = GetCustomerUseCase::new(repo.clone());

    let response = use_case.execute(id).await.expect("found");
    assert_eq!(response.legal_name, "Acme Corp");
    assert!(response.deletable);

    repo.mark_associated(id);
    let response = use_case.execute(id).await.expect("found");
    assert!(!response.deletable);
}

#[tokio::test]
async fn rejects_missing_customer() {
    let use_case = GetCustomerUseCase::new(FakeCustomers::default());
    assert!(matches!(
        use_case.execute(Uuid::new_v4()).await,
        Err(CustomerError::NotFound(_))
    ));
}
