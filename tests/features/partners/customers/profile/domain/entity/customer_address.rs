use app::features::partners::customers::profile::domain::entity::customer_address::CustomerAddress;
use uuid::Uuid;

#[test]
fn create_builds_address() {
    let customer_id = Uuid::new_v4();
    let address = CustomerAddress::create(customer_id, "Street".into(), true, true);
    assert_eq!(address.customer_id, customer_id);
    assert_eq!(address.address, "Street");
    assert!(address.billing);
    assert!(address.active);
    assert!(address.created_at.is_empty());
    assert!(!address.id.is_nil());
}
