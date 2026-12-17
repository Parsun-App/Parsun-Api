use app::features::procurement::purchases::returns::domain::entity::purchase_return_line_allocation::PurchaseReturnLineAllocation;
use uuid::Uuid;

#[test]
fn create_and_reconstitute_preserve_allocation() {
    let warehouse_id = Uuid::new_v4();
    let created = PurchaseReturnLineAllocation::create(warehouse_id, 3.5);
    assert!(!created.id().is_nil());
    assert_eq!(created.warehouse_id(), warehouse_id);
    assert_eq!(created.allocated(), 3.5);

    let id = Uuid::new_v4();
    let restored = PurchaseReturnLineAllocation::reconstitute(id, warehouse_id, 1.0);
    assert_eq!(restored.id(), id);
    assert_eq!(restored.allocated(), 1.0);
}
