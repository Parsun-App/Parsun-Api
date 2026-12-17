use app::features::partners::suppliers::domain::entity::supplier_phone::SupplierPhone;
use uuid::Uuid;

#[test]
fn create_builds_phone() {
    let supplier_id = Uuid::new_v4();
    let phone = SupplierPhone::create(supplier_id, "123".into());
    assert_eq!(phone.supplier_id, supplier_id);
    assert_eq!(phone.phone, "123");
    assert!(!phone.id.is_nil());
}
