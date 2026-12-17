use app::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use app::features::inventory::warehouses::management::application::exceptions::warehouse_not_active_exception::WarehouseNotActiveException;
use app::features::inventory::warehouses::management::application::exceptions::warehouse_not_found_exception::WarehouseNotFoundException;
use app::features::inventory::warehouses::management::domain::entity::warehouse::Warehouse;
use uuid::Uuid;

#[test]
fn create_normalizes_code_and_name_and_starts_active() {
    let warehouse = Warehouse::create(
        "  wh-01  ",
        "  Main Warehouse  ",
        Some("Calle 1".into()),
        Some("Distrito Capital".into()),
        Some("Caracas".into()),
        Some("1010".into()),
    )
    .expect("warehouse");

    assert_eq!(warehouse.code(), "WH-01");
    assert_eq!(warehouse.name(), "Main Warehouse");
    assert_eq!(warehouse.address(), Some("Calle 1"));
    assert_eq!(warehouse.state(), Some("Distrito Capital"));
    assert_eq!(warehouse.municipality(), Some("Caracas"));
    assert_eq!(warehouse.postal_code(), Some("1010"));
    assert!(warehouse.is_active());
    assert!(!warehouse.id().is_nil());
}

#[test]
fn create_rejects_blank_and_too_long_fields() {
    for code in ["", "   "] {
        let error = Warehouse::create(code, "Name", None, None, None, None).expect_err("blank code");
        assert!(matches!(error, WarehouseError::Validation(_)));
    }
    let long_code = "x".repeat(51);
    let error = Warehouse::create(&long_code, "Name", None, None, None, None).expect_err("long code");
    assert!(matches!(error, WarehouseError::Validation(_)));

    for name in ["", "   "] {
        let error = Warehouse::create("CODE", name, None, None, None, None).expect_err("blank name");
        assert!(matches!(error, WarehouseError::Validation(_)));
    }
    let long_name = "n".repeat(101);
    let error = Warehouse::create("CODE", &long_name, None, None, None, None).expect_err("long name");
    assert!(matches!(error, WarehouseError::Validation(_)));
}

#[test]
fn update_replaces_fields_and_optional_active_flag() {
    let mut warehouse = Warehouse::create("WH-1", "Original", None, None, None, None).expect("warehouse");
    warehouse
        .update(
            "Updated",
            Some("New address".into()),
            Some("Miranda".into()),
            None,
            Some("2000".into()),
            Some(false),
        )
        .expect("update");
    assert_eq!(warehouse.name(), "Updated");
    assert_eq!(warehouse.address(), Some("New address"));
    assert_eq!(warehouse.state(), Some("Miranda"));
    assert_eq!(warehouse.municipality(), None);
    assert_eq!(warehouse.postal_code(), Some("2000"));
    assert!(!warehouse.is_active());

    warehouse
        .update("Still Updated", None, None, None, None, None)
        .expect("update without active");
    assert_eq!(warehouse.name(), "Still Updated");
    assert!(!warehouse.is_active());
}

#[test]
fn update_rejects_invalid_name_without_mutating() {
    let mut warehouse =
        Warehouse::create("WH-2", "Original", Some("Address".into()), None, None, None).expect("warehouse");
    let error = warehouse
        .update("   ", None, None, None, None, Some(false))
        .expect_err("blank name");
    assert!(matches!(error, WarehouseError::Validation(_)));
    assert_eq!(warehouse.name(), "Original");
    assert!(warehouse.is_active());
    assert_eq!(warehouse.address(), Some("Address"));
}

#[test]
fn deactivate_sets_active_false() {
    let mut warehouse = Warehouse::create("WH-3", "Warehouse", None, None, None, None).expect("warehouse");
    warehouse.deactivate();
    assert!(!warehouse.is_active());
}

#[test]
fn reconstitute_normalizes_code_and_name() {
    let id = Uuid::new_v4();
    let warehouse = Warehouse::reconstitute(
        id,
        " wh-9 ".into(),
        " Name ".into(),
        None,
        None,
        None,
        None,
        false,
        "2026-01-01".into(),
        "2026-01-02".into(),
    );
    assert_eq!(warehouse.id(), id);
    assert_eq!(warehouse.code(), "WH-9");
    assert_eq!(warehouse.name(), "Name");
    assert!(!warehouse.is_active());
    assert_eq!(warehouse.created_at(), "2026-01-01");
    assert_eq!(warehouse.updated_at(), "2026-01-02");
}

#[test]
fn warehouse_errors_render_messages_and_map_laravel_errors() {
    let id = Uuid::new_v4();
    assert!(WarehouseError::NotFound(id).to_string().contains(&id.to_string()));
    assert!(WarehouseError::NotActive(id).to_string().contains(&id.to_string()));
    assert!(WarehouseError::DuplicateCode("WH".into()).to_string().contains("WH"));
    assert!(WarehouseError::HasActiveStock(id).to_string().contains(&id.to_string()));
    assert!(
        WarehouseError::HasAssociatedRecords(id)
            .to_string()
            .contains(&id.to_string())
    );
    assert_eq!(WarehouseError::Validation("bad".into()).to_string(), "bad");
    let from_laravel: WarehouseError =
        laravel::Error::new(500, std::io::Error::new(std::io::ErrorKind::Other, "boom")).into();
    assert!(matches!(from_laravel, WarehouseError::Infrastructure(_)));
    assert!(WarehouseNotFoundException(id).to_string().contains(&id.to_string()));
    assert!(WarehouseNotActiveException(id).to_string().contains(&id.to_string()));
}
