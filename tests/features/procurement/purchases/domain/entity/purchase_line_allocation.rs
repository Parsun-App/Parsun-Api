use app::features::procurement::purchases::domain::{
    entity::purchase_line_allocation::PurchaseLineAllocation, exceptions::PurchaseError,
    valueobjects::purchase_line_allocation_id::PurchaseLineAllocationId,
};
use uuid::Uuid;

#[test]
fn create_validates_positive_quantity() {
    let warehouse_id = Uuid::new_v4();
    let allocation = PurchaseLineAllocation::create(warehouse_id, 4.0).expect("allocation");
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.quantity(), 4.0);
    assert!(!allocation.id().value().is_nil());

    for quantity in [0.0, -1.0] {
        let error = PurchaseLineAllocation::create(warehouse_id, quantity).expect_err("invalid");
        assert!(matches!(error, PurchaseError::Validation(_)));
    }
}

#[test]
fn reconstitute_preserves_id() {
    let id = PurchaseLineAllocationId::new(Uuid::new_v4());
    let warehouse_id = Uuid::new_v4();
    let allocation = PurchaseLineAllocation::reconstitute(id, warehouse_id, 2.5);
    assert_eq!(allocation.id(), id);
    assert_eq!(allocation.warehouse_id(), warehouse_id);
    assert_eq!(allocation.quantity(), 2.5);
}
