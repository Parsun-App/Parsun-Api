use app::features::inventory::warehouses::management::application::create::request::create_warehouse_request::CreateWarehouseRequest;
use app::features::inventory::warehouses::management::application::create::use_case::create_warehouse_use_case::CreateWarehouseUseCase;
use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;

use crate::warehouses::management::domain::repository::warehouse_repository::FakeWarehouseRepository;

fn request(code: Option<&str>, name: Option<&str>) -> CreateWarehouseRequest {
    CreateWarehouseRequest {
        code: code.map(str::to_owned),
        name: name.map(str::to_owned),
        address: Some("Calle 1".into()),
        state: Some("Distrito Capital".into()),
        municipality: Some("Caracas".into()),
        postal_code: Some("1010".into()),
    }
}

#[tokio::test]
async fn creates_warehouse_with_normalized_code() {
    let repository = FakeWarehouseRepository::new();
    let use_case = CreateWarehouseUseCase::new(repository.clone());

    let response = use_case
        .execute(request(Some(" wh-01 "), Some("  Main  ")))
        .await
        .expect("created");

    assert_eq!(response.code, "WH-01");
    assert_eq!(response.name, "Main");
    assert_eq!(response.address.as_deref(), Some("Calle 1"));
    assert_eq!(response.state.as_deref(), Some("Distrito Capital"));
    assert_eq!(response.municipality.as_deref(), Some("Caracas"));
    assert_eq!(response.postal_code.as_deref(), Some("1010"));
    assert!(response.active);
    assert!(response.deletable);
    assert_eq!(repository.stored().len(), 1);
}

#[tokio::test]
async fn rejects_duplicate_code_case_insensitively() {
    let existing = Warehouse::create("WH-01", "Existing", None, None, None, None).expect("warehouse");
    let repository = FakeWarehouseRepository::with(vec![existing]);
    let use_case = CreateWarehouseUseCase::new(repository);

    let error = use_case
        .execute(request(Some("wh-01"), Some("Duplicate")))
        .await
        .expect_err("duplicate");
    assert!(matches!(error, WarehouseError::DuplicateCode(code) if code == "WH-01"));
}

#[tokio::test]
async fn rejects_blank_code_or_name() {
    let repository = FakeWarehouseRepository::new();
    let use_case = CreateWarehouseUseCase::new(repository);

    let error = use_case
        .execute(request(None, Some("Name")))
        .await
        .expect_err("blank code");
    assert!(matches!(error, WarehouseError::Validation(_)));

    let error = use_case
        .execute(request(Some("WH-2"), Some("   ")))
        .await
        .expect_err("blank name");
    assert!(matches!(error, WarehouseError::Validation(_)));
}
