use app::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use uuid::Uuid;

#[test]
fn wraps_and_generates_identifiers() {
    let id = Uuid::new_v4();
    assert_eq!(PurchaseId::new(id).value(), id);
    assert_eq!(PurchaseId::of(id).value(), id);
    assert_eq!(PurchaseId::new(id), PurchaseId::of(id));
    let generated = PurchaseId::generate();
    assert!(!generated.value().is_nil());
}
