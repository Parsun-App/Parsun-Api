use app::features::partners::customers::profile::application::mappers::customer_mapper::CustomerMapper;
use app::features::partners::customers::profile::domain::entity::customer::Customer;
use laravel::numeric::Decimal;

fn customer() -> Customer {
    let mut customer = Customer::create(
        7,
        "Acme Corp",
        "BUSINESS",
        "J-12345678-9",
        "Acme",
        30,
        Decimal::from(100i64),
    )
    .expect("customer");
    customer.add_email("a@b.com").expect("email");
    customer.add_phone("123").expect("phone");
    customer.add_address("Secondary", false, true).expect("a1");
    customer.add_address("Primary", true, true).expect("a2");
    customer.update_notes(Some("hello".into()));
    customer
}

#[test]
fn maps_list_response() {
    let customer = customer();
    let response = CustomerMapper::to_list(&customer, true);
    assert_eq!(response.id, customer.id.to_string());
    assert_eq!(response.code, 7);
    assert_eq!(response.legal_name, "Acme Corp");
    assert_eq!(response.alias, "Acme");
    assert_eq!(response.kind, "BUSINESS");
    assert_eq!(response.payment_type, "CREDIT");
    assert!(response.deletable);
    assert!(!response.portal_access);
}

#[test]
fn maps_detail_with_sorted_addresses_and_children() {
    let customer = customer();
    let response = CustomerMapper::to_detail(&customer, false);
    assert_eq!(response.id, customer.id.to_string());
    assert_eq!(response.emails.len(), 1);
    assert_eq!(response.phones.len(), 1);
    assert_eq!(response.addresses.len(), 2);
    assert!(response.addresses[0].billing);
    assert_eq!(response.addresses[0].address, "Primary");
    assert_eq!(response.notes.as_deref(), Some("hello"));
    assert_eq!(response.credit_days, 30);
    assert!(!response.deletable);
}

#[test]
fn maps_create_response() {
    let customer = customer();
    let response = CustomerMapper::to_create(&customer);
    assert_eq!(response.id, customer.id.to_string());
    assert_eq!(response.legal_name, "Acme Corp");
    assert_eq!(response.addresses.len(), 2);
    assert!(response.emails[0].customer_id == customer.id.to_string());
}
