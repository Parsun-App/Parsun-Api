use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::management::application::queries::use_case::get_warehouse_use_case::GetWarehouseUseCase;
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;

#[tokio::test]
async fn returns_warehouse_detail_with_deletable_flag() {
    let warehouse = Warehouse::create("WH-GET", "Get", Some("Address".into()), None, None, None).expect("warehouse");
    let id = warehouse.id();
    let repository = FakeWarehouseRepository::with(vec![warehouse]);
    let use_case = GetWarehouseUseCase::new(repository.clone());

    let response = use_case.execute(id).await.expect("found");
    assert_eq!(response.id, id);
    assert_eq!(response.code, "WH-GET");
    assert_eq!(response.name, "Get");
    assert!(response.deletable);

    repository.mark_associated(id);
    let response = use_case.execute(id).await.expect("found associated");
    assert!(!response.deletable);
}

#[tokio::test]
async fn rejects_missing_warehouse() {
    let use_case = GetWarehouseUseCase::new(FakeWarehouseRepository::new());
    let id = Uuid::new_v4();
    let error = use_case.execute(id).await.expect_err("missing");
    assert!(matches!(error, WarehouseError::NotFound(found) if found == id));
}
