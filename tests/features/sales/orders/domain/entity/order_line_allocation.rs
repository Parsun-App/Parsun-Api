use app::features::sales::orders::domain::entity::order_line_allocation::OrderLineAllocation;
use uuid::Uuid;

#[test]
fn create_sets_defaults_and_allocation() {
    let warehouse_id = Uuid::new_v4();
    let allocation = OrderLineAllocation::create(warehouse_id, 5.0);
    assert!(!allocation.id().is_nil());
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.allocated(), 5.0);
    assert_eq!(allocation.warehouse_code(), None);
    assert_eq!(allocation.warehouse_name(), None);
    assert_eq!(allocation.available_stock(), 0.0);
}

#[test]
fn reconstitute_preserves_optional_warehouse_metadata() {
    let id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let allocation = OrderLineAllocation::reconstitute(
        id,
        warehouse_id,
        Some("W-01".into()),
        Some("Principal".into()),
        3.0,
        10.0,
    );
    assert_eq!(allocation.id(), id);
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.warehouse_code(), Some("W-01"));
    assert_eq!(allocation.warehouse_name(), Some("Principal"));
    assert_eq!(allocation.allocated(), 3.0);
    assert_eq!(allocation.available_stock(), 10.0);
}
