use app::features::partners::customers::profile::domain::entity::customer_email::CustomerEmail;
use uuid::Uuid;

#[test]
fn create_builds_email() {
    let customer_id = Uuid::new_v4();
    let email = CustomerEmail::create(customer_id, "a@b.com".into());
    assert_eq!(email.customer_id, customer_id);
    assert_eq!(email.email, "a@b.com");
    assert!(!email.id.is_nil());
}
