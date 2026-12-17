use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::application::portal::request::change_customer_portal_password_request::ChangeCustomerPortalPasswordRequest;
use app::features::partners::customers::profile::application::portal::use_case::change_customer_portal_password_use_case::ChangeCustomerPortalPasswordUseCase;
use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use app::features::partners::customers::profile::domain::repository::customer_repository::{CustomerFilters, CustomerRepository};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

#[derive(Default, Clone)]
struct FakeCustomers {
    customers: Arc<Mutex<Vec<Customer>>>,
}

impl FakeCustomers {
    fn with(customers: Vec<Customer>) -> Self {
        Self {
            customers: Arc::new(Mutex::new(customers)),
        }
    }
    fn stored(&self) -> Vec<Customer> {
        self.customers.lock().expect("lock").clone()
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
    async fn has_associated_records(&self, _id: Uuid) -> Result<bool, CustomerError> {
        Ok(false)
    }
    async fn ids_with_associated_records(&self, _ids: &[Uuid]) -> Result<HashSet<Uuid>, CustomerError> {
        Ok(HashSet::new())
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

#[laravel::test]
async fn changes_portal_password_with_hash(_app: Application) {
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
    let use_case = ChangeCustomerPortalPasswordUseCase::new(repo.clone());

    use_case
        .execute(
            id,
            ChangeCustomerPortalPasswordRequest {
                new_password: Some("secret123".into()),
            },
        )
        .await
        .expect("changed");

    let stored = &repo.stored()[0];
    let hash = stored.portal_password.clone().expect("password");
    assert_ne!(hash, "secret123");
    assert!(laravel::hash::check("secret123", &hash).await);
}

#[tokio::test]
async fn validates_password_length_and_customer_existence() {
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
    let use_case = ChangeCustomerPortalPasswordUseCase::new(FakeCustomers::with(vec![customer]));

    for value in [
        None,
        Some("".to_owned()),
        Some("12345".to_owned()),
        Some("x".repeat(101)),
    ] {
        let error = use_case
            .execute(id, ChangeCustomerPortalPasswordRequest { new_password: value })
            .await
            .expect_err("invalid password");
        assert!(matches!(error, CustomerError::Validation(_)));
    }

    let error = use_case
        .execute(
            Uuid::new_v4(),
            ChangeCustomerPortalPasswordRequest {
                new_password: Some("secret123".into()),
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, CustomerError::NotFound(_)));
}
