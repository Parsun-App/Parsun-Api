use app::features::partners::suppliers::domain::valueobjects::supplier_id::SupplierId;
use uuid::Uuid;

#[test]
fn generates_new_and_preserves_id() {
    let generated = SupplierId::generate();
    assert!(!generated.value().is_nil());
    let raw = Uuid::new_v4();
    assert_eq!(SupplierId::new(raw).value(), raw);
}
