use app::features::sales::invoices::returns::domain::entity::return_line_allocation::ReturnLineAllocation;
use uuid::Uuid;

#[test]
fn create_and_reconstitute_restore_allocation() {
    let warehouse_id = Uuid::new_v4();
    let created = ReturnLineAllocation::create(warehouse_id, 3.0);
    assert!(!created.id().is_nil());
    assert_eq!(created.warehouse_id(), warehouse_id);
    assert_eq!(created.warehouse_name(), "");
    assert_eq!(created.allocated(), 3.0);

    let id = Uuid::new_v4();
    let restored = ReturnLineAllocation::reconstitute(id, warehouse_id, "Main".into(), 4.0);
    assert_eq!(restored.id(), id);
    assert_eq!(restored.warehouse_id(), warehouse_id);
    assert_eq!(restored.warehouse_name(), "Main");
    assert_eq!(restored.allocated(), 4.0);
}
