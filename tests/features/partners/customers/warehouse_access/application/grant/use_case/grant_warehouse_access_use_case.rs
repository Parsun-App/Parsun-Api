use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use app::features::partners::customers::profile::domain::repository::customer_repository::{CustomerFilters, CustomerRepository};
use app::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use app::features::partners::customers::warehouse_access::application::grant::use_case::grant_warehouse_access_use_case::GrantWarehouseAccessUseCase;
use app::features::partners::customers::warehouse_access::application::ports::r#out::model::warehouse_snapshot::WarehouseSnapshot;
use app::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use app::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;
use uuid::Uuid;

struct FakeCustomers {
    exists: bool,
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
    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Customer>, CustomerError> {
        Ok(None)
    }
    async fn exists_by_id(&self, _id: Uuid) -> Result<bool, CustomerError> {
        Ok(self.exists)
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

#[derive(Default, Clone)]
struct FakeAccess {
    accesses: Arc<Mutex<Vec<CustomerWarehouseAccess>>>,
    warehouses: Arc<Mutex<Vec<WarehouseSnapshot>>>,
}

impl FakeAccess {
    fn with_warehouse(id: Uuid, name: &str) -> Self {
        Self {
            accesses: Arc::default(),
            warehouses: Arc::new(Mutex::new(vec![WarehouseSnapshot {
                id,
                name: name.to_owned(),
            }])),
        }
    }
}

impl CustomerWarehouseAccessRepository for FakeAccess {
    async fn save(&self, access: &CustomerWarehouseAccess) -> Result<CustomerWarehouseAccess, WarehouseAccessError> {
        self.accesses.lock().expect("lock").push(access.clone());
        Ok(access.clone())
    }
    async fn find_by_customer_and_warehouse(
        &self,
        customer_id: Uuid,
        warehouse_id: Uuid,
    ) -> Result<Option<CustomerWarehouseAccess>, WarehouseAccessError> {
        Ok(self
            .accesses
            .lock()
            .expect("lock")
            .iter()
            .find(|a| a.customer_id == customer_id && a.warehouse_id == warehouse_id)
            .cloned())
    }
    async fn find_by_customer(&self, customer_id: Uuid) -> Result<Vec<CustomerWarehouseAccess>, WarehouseAccessError> {
        Ok(self
            .accesses
            .lock()
            .expect("lock")
            .iter()
            .filter(|a| a.customer_id == customer_id)
            .cloned()
            .collect())
    }
    async fn delete(&self, access: &CustomerWarehouseAccess) -> Result<(), WarehouseAccessError> {
        self.accesses.lock().expect("lock").retain(|a| a.id != access.id);
        Ok(())
    }
    async fn exists(&self, customer_id: Uuid, warehouse_id: Uuid) -> Result<bool, WarehouseAccessError> {
        Ok(self
            .accesses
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

#[tokio::test]
async fn grants_access_when_customer_and_warehouse_exist() {
    let customer_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let granted_by = Uuid::new_v4();
    let repo = FakeAccess::with_warehouse(warehouse_id, "Main");
    let use_case = GrantWarehouseAccessUseCase::new(repo.clone(), FakeCustomers { exists: true });

    let response = use_case
        .execute(customer_id, warehouse_id, granted_by)
        .await
        .expect("granted");
    assert_eq!(response.customer_id, customer_id);
    assert_eq!(response.warehouse_id, warehouse_id);
    assert_eq!(response.warehouse_name, "Main");
    assert_eq!(repo.accesses.lock().expect("lock").len(), 1);
}

#[tokio::test]
async fn rejects_missing_customer_warehouse_and_duplicate() {
    let customer_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let repo = FakeAccess::with_warehouse(warehouse_id, "Main");
    let use_case = GrantWarehouseAccessUseCase::new(repo.clone(), FakeCustomers { exists: false });
    let error = use_case
        .execute(customer_id, warehouse_id, Uuid::new_v4())
        .await
        .expect_err("missing customer");
    assert!(matches!(error, WarehouseAccessError::CustomerNotFound(_)));

    let use_case = GrantWarehouseAccessUseCase::new(repo.clone(), FakeCustomers { exists: true });
    let missing_wh = Uuid::new_v4();
    let error = use_case
        .execute(customer_id, missing_wh, Uuid::new_v4())
        .await
        .expect_err("missing warehouse");
    assert!(matches!(error, WarehouseAccessError::WarehouseNotFound(id) if id == missing_wh));

    use_case
        .execute(customer_id, warehouse_id, Uuid::new_v4())
        .await
        .expect("first");
    let error = use_case
        .execute(customer_id, warehouse_id, Uuid::new_v4())
        .await
        .expect_err("duplicate");
    assert!(matches!(error, WarehouseAccessError::AlreadyExists(_, _)));
}
