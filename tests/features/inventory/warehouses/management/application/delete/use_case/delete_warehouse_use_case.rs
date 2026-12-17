use app::features::inventory::warehouses::management::application::delete::use_case::delete_warehouse_use_case::DeleteWarehouseUseCase;
use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;

#[tokio::test]
async fn deactivates_warehouse() {
    let warehouse = Warehouse::create("WH-DEL", "Delete", None, None, None, None).expect("warehouse");
    let id = warehouse.id();
    let repository = FakeWarehouseRepository::with(vec![warehouse]);
    let use_case = DeleteWarehouseUseCase::new(repository.clone());

    use_case.execute(id).await.expect("deleted");
    assert!(!repository.stored()[0].is_active());
}

#[tokio::test]
async fn rejects_missing_or_associated_warehouse() {
    let repository = FakeWarehouseRepository::new();
    let use_case = DeleteWarehouseUseCase::new(repository.clone());
    let missing = Uuid::new_v4();
    let error = use_case.execute(missing).await.expect_err("missing");
    assert!(matches!(error, WarehouseError::NotFound(id) if id == missing));

    let warehouse = Warehouse::create("WH-ASSOC", "Associated", None, None, None, None).expect("warehouse");
    let id = warehouse.id();
    let repository = FakeWarehouseRepository::with(vec![warehouse]);
    repository.mark_associated(id);
    let use_case = DeleteWarehouseUseCase::new(repository.clone());
    let error = use_case.execute(id).await.expect_err("associated");
    assert!(matches!(error, WarehouseError::HasAssociatedRecords(found) if found == id));
    assert!(repository.stored()[0].is_active());
}
