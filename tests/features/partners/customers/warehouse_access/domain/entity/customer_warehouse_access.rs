use app::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use uuid::Uuid;

#[test]
fn create_builds_access() {
    let customer_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let granted_by = Uuid::new_v4();
    let access = CustomerWarehouseAccess::create(customer_id, warehouse_id, granted_by);
    assert_eq!(access.customer_id, customer_id);
    assert_eq!(access.warehouse_id, warehouse_id);
    assert_eq!(access.granted_by, granted_by);
    assert!(access.granted_at.is_empty());
    assert!(!access.id.is_nil());
}

#[test]
fn reconstitute_preserves_fields() {
    let id = Uuid::new_v4();
    let customer_id = Uuid::new_v4();
    let warehouse_id = Uuid::new_v4();
    let granted_by = Uuid::new_v4();
    let access =
        CustomerWarehouseAccess::reconstitute(id, customer_id, warehouse_id, "2026-01-01T00:00:00".into(), granted_by);
    assert_eq!(access.id, id);
    assert_eq!(access.customer_id, customer_id);
    assert_eq!(access.warehouse_id, warehouse_id);
    assert_eq!(access.granted_at, "2026-01-01T00:00:00");
    assert_eq!(access.granted_by, granted_by);
}
