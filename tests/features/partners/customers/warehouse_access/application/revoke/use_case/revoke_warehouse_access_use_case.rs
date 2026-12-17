use std::sync::{Arc, Mutex};

use app::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;
use app::features::partners::customers::warehouse_access::application::ports::r#out::model::warehouse_snapshot::WarehouseSnapshot;
use app::features::partners::customers::warehouse_access::application::revoke::use_case::revoke_warehouse_access_use_case::RevokeWarehouseAccessUseCase;
use app::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use app::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;
use uuid::Uuid;

#[derive(Default, Clone)]
struct FakeAccess {
    accesses: Arc<Mutex<Vec<CustomerWarehouseAccess>>>,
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
    async fn find_warehouse(&self, _warehouse_id: Uuid) -> Result<Option<WarehouseSnapshot>, WarehouseAccessError> {
        Ok(None)
    }
}

#[tokio::test]
async fn revokes_existing_access_and_rejects_missing() {
    let customer_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let repo = FakeAccess::default();
    repo.save(&CustomerWarehouseAccess::create(
        customer_id,
        warehouse_id,
        Uuid::new_v4(),
    ))
    .await
    .expect("save");
    let use_case = RevokeWarehouseAccessUseCase::new(repo.clone());

    use_case.execute(customer_id, warehouse_id).await.expect("revoked");
    assert!(!repo.exists(customer_id, warehouse_id).await.expect("query"));

    let error = use_case.execute(customer_id, warehouse_id).await.expect_err("missing");
    assert!(matches!(error, WarehouseAccessError::NotFound(_, _)));
}
