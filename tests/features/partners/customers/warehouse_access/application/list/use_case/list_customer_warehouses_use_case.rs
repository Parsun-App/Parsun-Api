use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use app::features::partners::customers::profile::domain::repository::customer_repository::{CustomerFilters, CustomerRepository};
use app::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use app::features::partners::customers::warehouse_access::application::list::use_case::list_customer_warehouses_use_case::ListCustomerWarehousesUseCase;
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

#[derive(Clone)]
struct FakeAccess {
    accesses: Vec<CustomerWarehouseAccess>,
    warehouses: Vec<WarehouseSnapshot>,
}

impl CustomerWarehouseAccessRepository for FakeAccess {
    async fn save(&self, access: &CustomerWarehouseAccess) -> Result<CustomerWarehouseAccess, WarehouseAccessError> {
        Ok(access.clone())
    }
    async fn find_by_customer_and_warehouse(
        &self,
        _customer_id: Uuid,
        _warehouse_id: Uuid,
    ) -> Result<Option<CustomerWarehouseAccess>, WarehouseAccessError> {
        Ok(None)
    }
    async fn find_by_customer(&self, customer_id: Uuid) -> Result<Vec<CustomerWarehouseAccess>, WarehouseAccessError> {
        Ok(self
            .accesses
            .iter()
            .filter(|a| a.customer_id == customer_id)
            .cloned()
            .collect())
    }
    async fn delete(&self, _access: &CustomerWarehouseAccess) -> Result<(), WarehouseAccessError> {
        Ok(())
    }
    async fn exists(&self, _customer_id: Uuid, _warehouse_id: Uuid) -> Result<bool, WarehouseAccessError> {
        Ok(false)
    }
    async fn find_warehouse(&self, warehouse_id: Uuid) -> Result<Option<WarehouseSnapshot>, WarehouseAccessError> {
        Ok(self.warehouses.iter().find(|w| w.id == warehouse_id).cloned())
    }
}

#[tokio::test]
async fn lists_customer_warehouses_with_names_and_unknown_fallback() {
    let customer_id = Uuid::new_v4();
    let known_wh = Uuid::new_v4();
    let missing_wh = Uuid::new_v4();
    let mut first = CustomerWarehouseAccess::create(customer_id, known_wh, Uuid::new_v4());
    first.id = Uuid::new_v4();
    let second = CustomerWarehouseAccess::create(customer_id, missing_wh, Uuid::new_v4());
    let repo = FakeAccess {
        accesses: vec![first, second],
        warehouses: vec![WarehouseSnapshot {
            id: known_wh,
            name: "Main".into(),
        }],
    };
    let use_case = ListCustomerWarehousesUseCase::new(repo, FakeCustomers { exists: true });

    let rows = use_case.execute(customer_id).await.expect("list");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].warehouse_name, "Main");
    assert_eq!(rows[1].warehouse_name, "Unknown");
}

#[tokio::test]
async fn rejects_missing_customer() {
    let repo = FakeAccess {
        accesses: Vec::new(),
        warehouses: Vec::new(),
    };
    let use_case = ListCustomerWarehousesUseCase::new(repo, FakeCustomers { exists: false });
    let error = use_case.execute(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, WarehouseAccessError::CustomerNotFound(_)));
}
