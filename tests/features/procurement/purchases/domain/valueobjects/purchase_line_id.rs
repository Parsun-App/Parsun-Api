use app::features::procurement::purchases::domain::valueobjects::purchase_line_id::PurchaseLineId;
use uuid::Uuid;

#[test]
fn wraps_and_generates_line_ids() {
    let id = Uuid::new_v4();
    assert_eq!(PurchaseLineId::new(id).value(), id);
    assert_eq!(PurchaseLineId::of(id).value(), id);
    assert!(!PurchaseLineId::generate().value().is_nil());
}
