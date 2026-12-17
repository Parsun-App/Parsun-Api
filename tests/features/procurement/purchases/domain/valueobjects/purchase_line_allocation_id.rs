use app::features::procurement::purchases::domain::valueobjects::purchase_line_allocation_id::PurchaseLineAllocationId;
use uuid::Uuid;

#[test]
fn wraps_and_generates_allocation_ids() {
    let id = Uuid::new_v4();
    assert_eq!(PurchaseLineAllocationId::new(id).value(), id);
    assert!(!PurchaseLineAllocationId::generate().value().is_nil());
}
