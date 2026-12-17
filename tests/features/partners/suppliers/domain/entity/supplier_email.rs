use app::features::partners::suppliers::domain::entity::supplier_email::SupplierEmail;
use uuid::Uuid;

#[test]
fn create_builds_email() {
    let supplier_id = Uuid::new_v4();
    let email = SupplierEmail::create(supplier_id, "a@b.com".into());
    assert_eq!(email.supplier_id, supplier_id);
    assert_eq!(email.email, "a@b.com");
    assert!(!email.id.is_nil());
}
