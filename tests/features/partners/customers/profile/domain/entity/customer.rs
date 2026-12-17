use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use laravel::numeric::Decimal;

fn base() -> Customer {
    Customer::create(
        1,
        "Acme Corp",
        "BUSINESS",
        "J-12345678-9",
        "Acme",
        30,
        Decimal::from(100i64),
    )
    .expect("customer")
}

#[test]
fn create_validates_and_initializes_defaults() {
    let customer = base();
    assert_eq!(customer.code, 1);
    assert_eq!(customer.legal_name, "Acme Corp");
    assert_eq!(customer.rif, "J-12345678-9");
    assert_eq!(customer.alias, "Acme");
    assert_eq!(customer.credit_days, 30);
    assert!(customer.active);
    assert!(!customer.portal_access);
    assert!(customer.portal_password.is_none());
    assert_eq!(customer.payment_type(), "CREDIT");
    assert!(!customer.id.is_nil());
}

#[test]
fn payment_type_is_cash_when_limit_is_zero() {
    let customer = Customer::create(
        2,
        "Cash Co",
        "INDIVIDUAL",
        "V-12345678-9",
        "Cash",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    assert_eq!(customer.payment_type(), "CASH");
}

#[test]
fn create_rejects_invalid_inputs() {
    let cases = [
        Customer::create(0, "Acme", "BUSINESS", "J-12345678-9", "Acme", 0, Decimal::from(0i64)),
        Customer::create(1, " ", "BUSINESS", "J-12345678-9", "Acme", 0, Decimal::from(0i64)),
        Customer::create(1, "Acme", "UNKNOWN", "J-12345678-9", "Acme", 0, Decimal::from(0i64)),
        Customer::create(1, "Acme", "BUSINESS", "BAD", "Acme", 0, Decimal::from(0i64)),
        Customer::create(1, "Acme", "BUSINESS", "J-12345678-9", "A", 0, Decimal::from(0i64)),
        Customer::create(1, "Acme", "BUSINESS", "J-12345678-9", "Acme", 366, Decimal::from(0i64)),
        Customer::create(1, "Acme", "BUSINESS", "J-12345678-9", "Acme", 0, Decimal::from(-1i64)),
    ];
    for result in cases {
        assert!(matches!(result, Err(CustomerError::Validation(_))));
    }
}

#[test]
fn update_methods_change_valid_values() {
    let mut customer = base();
    customer.update_legal_name("  New Name  ").expect("legal name");
    customer.update_type("GOVERNMENT").expect("type");
    customer.update_rif("v-12345678-9").expect("rif");
    customer.update_alias("  New Alias  ").expect("alias");
    customer.update_credit_days(365).expect("days");
    customer.update_credit_limit(Decimal::from(500i64)).expect("limit");
    customer.update_notes(Some("Note".into()));
    customer.update_price_type_id(None);
    assert_eq!(customer.legal_name, "New Name");
    assert_eq!(customer.kind.as_str(), "GOVERNMENT");
    assert_eq!(customer.rif, "V-12345678-9");
    assert_eq!(customer.alias, "New Alias");
    assert_eq!(customer.credit_days, 365);
    assert_eq!(customer.notes.as_deref(), Some("Note"));
}

#[test]
fn update_rejects_invalid_values_without_mutation() {
    let mut customer = base();
    assert!(customer.update_legal_name(" ").is_err());
    assert!(customer.update_type("BAD").is_err());
    assert!(customer.update_rif("BAD").is_err());
    assert!(customer.update_alias("x").is_err());
    assert!(customer.update_credit_days(-1).is_err());
    assert!(customer.update_credit_limit(Decimal::from(-1i64)).is_err());
    assert_eq!(customer.legal_name, "Acme Corp");
    assert_eq!(customer.credit_days, 30);
}

#[test]
fn add_email_normalizes_and_validates() {
    let mut customer = base();
    customer.add_email("  USER@Example.COM ").expect("email");
    assert_eq!(customer.emails.len(), 1);
    assert_eq!(customer.emails[0].email, "user@example.com");
    assert_eq!(customer.emails[0].customer_id, customer.id);
    assert!(customer.add_email("not-an-email").is_err());
}

#[test]
fn add_phone_trims_and_rejects_blank() {
    let mut customer = base();
    customer.add_phone("  +58 555 1234 ").expect("phone");
    assert_eq!(customer.phones[0].phone, "+58 555 1234");
    assert!(customer.add_phone("   ").is_err());
}

#[test]
fn add_address_keeps_single_billing_address() {
    let mut customer = base();
    customer.add_address("  Street 1 ", true, true).expect("a1");
    customer.add_address("Street 2", true, true).expect("a2");
    assert_eq!(customer.addresses.len(), 2);
    assert!(!customer.addresses[0].billing);
    assert!(customer.addresses[1].billing);
    assert_eq!(customer.addresses[0].address, "Street 1");
    assert!(customer.add_address("  ", false, true).is_err());
}

#[test]
fn clear_and_active_helpers_work() {
    let mut customer = base();
    customer.add_email("a@b.com").expect("email");
    customer.add_phone("123").expect("phone");
    customer.add_address("Street", false, true).expect("address");
    customer.clear_emails();
    customer.clear_phones();
    customer.clear_addresses();
    assert!(customer.emails.is_empty());
    assert!(customer.phones.is_empty());
    assert!(customer.addresses.is_empty());
    customer.deactivate();
    assert!(!customer.active);
    customer.activate();
    assert!(customer.active);
}

#[test]
fn portal_access_helpers_validate_and_toggle() {
    let mut customer = base();
    assert!(customer.enable_portal_access(" ").is_err());
    customer.enable_portal_access("hash").expect("enable");
    assert!(customer.portal_access);
    assert_eq!(customer.portal_password.as_deref(), Some("hash"));
    assert!(customer.change_portal_password("").is_err());
    customer.change_portal_password("new-hash").expect("change");
    assert_eq!(customer.portal_password.as_deref(), Some("new-hash"));
    customer.disable_portal_access();
    assert!(!customer.portal_access);
}

#[test]
fn sorted_addresses_places_billing_first() {
    let mut customer = base();
    customer.add_address("Secondary", false, true).expect("a1");
    customer.add_address("Primary", true, true).expect("a2");
    let sorted = customer.sorted_addresses();
    assert!(sorted[0].billing);
    assert_eq!(sorted[0].address, "Primary");
    assert_eq!(sorted[1].address, "Secondary");
}

#[test]
fn reconstitute_rejects_invalid_type() {
    let error = Customer::reconstitute(
        uuid::Uuid::new_v4(),
        1,
        "Name".into(),
        "BAD".into(),
        "J-12345678-9".into(),
        "Alias".into(),
        0,
        Decimal::from(0i64),
        true,
        false,
        None,
        String::new(),
        String::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        None,
        None,
    )
    .expect_err("invalid type");
    assert!(matches!(error, CustomerError::Validation(_)));
}
