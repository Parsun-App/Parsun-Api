use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::management::application::update::request::update_warehouse_request::UpdateWarehouseRequest;
use app::features::inventory::warehouses::management::application::update::use_case::update_warehouse_use_case::UpdateWarehouseUseCase;
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use uuid::Uuid;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;

fn request(name: Option<&str>, active: Option<bool>) -> UpdateWarehouseRequest {
    UpdateWarehouseRequest {
        name: name.map(str::to_owned),
        address: Some("Updated address".into()),
        state: Some("Miranda".into()),
        municipality: Some("Petare".into()),
        postal_code: Some("1070".into()),
        active,
    }
}

#[tokio::test]
async fn updates_warehouse_and_persists_changes() {
    let warehouse = Warehouse::create("WH-1", "Original", None, None, None, None).expect("warehouse");
    let id = warehouse.id();
    let repository = FakeWarehouseRepository::with(vec![warehouse]);
    let use_case = UpdateWarehouseUseCase::new(repository.clone());

    let response = use_case
        .execute(id, request(Some("Updated"), Some(false)))
        .await
        .expect("updated");

    assert_eq!(response.name, "Updated");
    assert_eq!(response.address.as_deref(), Some("Updated address"));
    assert_eq!(response.state.as_deref(), Some("Miranda"));
    assert_eq!(response.municipality.as_deref(), Some("Petare"));
    assert_eq!(response.postal_code.as_deref(), Some("1070"));
    assert!(!response.active);
    assert!(!repository.stored()[0].is_active());
}

#[tokio::test]
async fn keeps_active_when_not_provided() {
    let warehouse = Warehouse::create("WH-1", "Original", None, None, None, None).expect("warehouse");
    let id = warehouse.id();
    let repository = FakeWarehouseRepository::with(vec![warehouse]);
    let use_case = UpdateWarehouseUseCase::new(repository.clone());
    let response = use_case
        .execute(id, request(Some("Updated"), None))
        .await
        .expect("updated");
    assert!(response.active);
}

#[tokio::test]
async fn rejects_missing_warehouse_or_invalid_name() {
    let repository = FakeWarehouseRepository::new();
    let use_case = UpdateWarehouseUseCase::new(repository);
    let missing = Uuid::new_v4();
    let error = use_case
        .execute(missing, request(Some("Name"), None))
        .await
        .expect_err("missing");
    assert!(matches!(error, WarehouseError::NotFound(id) if id == missing));

    let warehouse = Warehouse::create("WH-2", "Original", None, None, None, None).expect("warehouse");
    let id = warehouse.id();
    let repository = FakeWarehouseRepository::with(vec![warehouse]);
    let use_case = UpdateWarehouseUseCase::new(repository.clone());
    let error = use_case
        .execute(id, request(Some("   "), None))
        .await
        .expect_err("blank name");
    assert!(matches!(error, WarehouseError::Validation(_)));
    assert_eq!(repository.stored()[0].name(), "Original");
}
