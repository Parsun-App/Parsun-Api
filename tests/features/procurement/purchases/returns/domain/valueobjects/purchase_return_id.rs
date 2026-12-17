use app::features::procurement::purchases::returns::domain::valueobjects::purchase_return_id::PurchaseReturnId;
use uuid::Uuid;

#[test]
fn wraps_and_generates_return_ids() {
    let id = Uuid::new_v4();
    assert_eq!(PurchaseReturnId::of(id).value(), id);
    assert!(!PurchaseReturnId::generate().value().is_nil());
}
