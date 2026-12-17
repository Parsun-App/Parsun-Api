use app::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use laravel::numeric::Decimal;

fn base() -> Supplier {
    Supplier::create(1, "Supplier Corp", "JURIDICO", "J-12345678-9", "Supplier").expect("supplier")
}

#[test]
fn create_validates_and_initializes_defaults() {
    let supplier = base();
    assert_eq!(supplier.code, 1);
    assert_eq!(supplier.legal_name, "Supplier Corp");
    assert_eq!(supplier.kind.as_str(), "JURIDICO");
    assert_eq!(supplier.rif, "J-12345678-9");
    assert_eq!(supplier.alias, "Supplier");
    assert_eq!(supplier.credit_days, 0);
    assert_eq!(supplier.credit_limit, Decimal::from(0i64));
    assert!(supplier.active);
    assert!(supplier.notes.is_none());
    assert!(!supplier.id.is_nil());
}

#[test]
fn create_rejects_invalid_inputs() {
    let cases = [
        Supplier::create(0, "Supplier", "JURIDICO", "J-12345678-9", "Supplier"),
        Supplier::create(1, " ", "JURIDICO", "J-12345678-9", "Supplier"),
        Supplier::create(1, "Supplier", "BAD", "J-12345678-9", "Supplier"),
        Supplier::create(1, "Supplier", "JURIDICO", "BAD", "Supplier"),
        Supplier::create(1, "Supplier", "JURIDICO", "J-12345678-9", " "),
        Supplier::create(1, "Supplier", "JURIDICO", "J-12345678-9", &"x".repeat(101)),
    ];
    for result in cases {
        assert!(matches!(result, Err(SupplierError::Validation(_))));
    }
}

#[test]
fn update_methods_change_values_and_validate() {
    let mut supplier = base();
    supplier.update_legal_name("New Name").expect("name");
    supplier.update_type("NATURAL").expect("type");
    supplier.update_rif("v-12345678-9").expect("rif");
    supplier.update_alias("New Alias").expect("alias");
    supplier.update_credit_days(30).expect("days");
    supplier.update_credit_limit(Decimal::from(80i64)).expect("limit");
    supplier.update_notes(Some("note".into()));
    assert_eq!(supplier.legal_name, "New Name");
    assert_eq!(supplier.kind.as_str(), "NATURAL");
    assert_eq!(supplier.rif, "V-12345678-9");
    assert_eq!(supplier.alias, "New Alias");
    assert_eq!(supplier.credit_days, 30);
    assert_eq!(supplier.notes.as_deref(), Some("note"));

    assert!(supplier.update_legal_name(" ").is_err());
    assert!(supplier.update_type("BAD").is_err());
    assert!(supplier.update_rif("BAD").is_err());
    assert!(supplier.update_alias(" ").is_err());
    assert!(supplier.update_credit_days(400).is_err());
    assert!(supplier.update_credit_limit(Decimal::from(-1i64)).is_err());
}

#[test]
fn contact_helpers_validate_and_clear() {
    let mut supplier = base();
    supplier.add_email("  A@B.COM ").expect("email");
    supplier.add_phone(" 123 ").expect("phone");
    supplier.add_address(" Street 1 ", true, true).expect("addr");
    assert_eq!(supplier.emails[0].email, "a@b.com");
    assert_eq!(supplier.phones[0].phone, "123");
    assert_eq!(supplier.addresses[0].address, "Street 1");
    assert!(supplier.add_email("bad").is_err());
    assert!(supplier.add_phone(" ").is_err());
    assert!(supplier.add_address(" ", false, true).is_err());
    supplier.clear_emails();
    supplier.clear_phones();
    supplier.clear_addresses();
    assert!(supplier.emails.is_empty());
    assert!(supplier.phones.is_empty());
    assert!(supplier.addresses.is_empty());
}

#[test]
fn keeps_single_billing_address_and_orders_them() {
    let mut supplier = base();
    supplier.add_address("Secondary", false, true).expect("a1");
    supplier.add_address("Primary", true, true).expect("a2");
    supplier.add_address("Third", true, true).expect("a3");
    assert!(!supplier.addresses[0].billing);
    assert!(!supplier.addresses[1].billing);
    assert!(supplier.addresses[2].billing);
    let sorted = supplier.sorted_addresses();
    assert_eq!(sorted[0].address, "Third");
    assert!(sorted[0].billing);
}

#[test]
fn activate_and_deactivate_toggle_active() {
    let mut supplier = base();
    supplier.deactivate();
    assert!(!supplier.active);
    supplier.activate();
    assert!(supplier.active);
}

#[test]
fn reconstitute_rejects_invalid_type() {
    let error = Supplier::reconstitute(
        uuid::Uuid::new_v4(),
        1,
        "Name".into(),
        "BAD".into(),
        "J-12345678-9".into(),
        "Alias".into(),
        0,
        Decimal::from(0i64),
        None,
        true,
        String::new(),
        String::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect_err("invalid type");
    assert!(matches!(error, SupplierError::Validation(_)));
}
