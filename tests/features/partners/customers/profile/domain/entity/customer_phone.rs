use app::features::partners::customers::profile::domain::entity::customer_phone::CustomerPhone;
use uuid::Uuid;

#[test]
fn create_builds_phone() {
    let customer_id = Uuid::new_v4();
    let phone = CustomerPhone::create(customer_id, "123".into());
    assert_eq!(phone.customer_id, customer_id);
    assert_eq!(phone.phone, "123");
    assert!(!phone.id.is_nil());
}
