use app::features::partners::suppliers::domain::entity::supplier_address::SupplierAddress;
use uuid::Uuid;

#[test]
fn create_builds_address() {
    let supplier_id = Uuid::new_v4();
    let address = SupplierAddress::create(supplier_id, "Street".into(), true, true);
    assert_eq!(address.supplier_id, supplier_id);
    assert_eq!(address.address, "Street");
    assert!(address.billing);
    assert!(address.active);
    assert!(address.created_at.is_empty());
    assert!(!address.id.is_nil());
}
