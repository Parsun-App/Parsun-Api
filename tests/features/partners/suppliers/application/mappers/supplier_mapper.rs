use app::features::partners::suppliers::application::mappers::supplier_mapper::SupplierMapper;
use app::features::partners::suppliers::domain::entity::supplier::Supplier;

fn supplier() -> Supplier {
    let mut supplier = Supplier::create(5, "Supplier Corp", "JURIDICO", "J-12345678-9", "Supplier").expect("supplier");
    supplier.add_email("a@b.com").expect("email");
    supplier.add_phone("123").expect("phone");
    supplier.add_address("Secondary", false, true).expect("a1");
    supplier.add_address("Primary", true, true).expect("a2");
    supplier.update_notes(Some("notes".into()));
    supplier
}

#[test]
fn maps_list_response() {
    let supplier = supplier();
    let response = SupplierMapper::to_list(&supplier, true);
    assert_eq!(response.id, supplier.id.to_string());
    assert_eq!(response.code, 5);
    assert_eq!(response.legal_name, "Supplier Corp");
    assert_eq!(response.kind, "JURIDICO");
    assert!(response.has_purchases);
}

#[test]
fn maps_detail_with_sorted_addresses() {
    let supplier = supplier();
    let response = SupplierMapper::to_detail(&supplier, false);
    assert_eq!(response.emails.len(), 1);
    assert_eq!(response.phones.len(), 1);
    assert_eq!(response.emails[0].email, "a@b.com");
    assert_eq!(response.phones[0].phone, "123");
    assert!(response.addresses[0].billing);
    assert_eq!(response.addresses[0].address, "Primary");
    assert_eq!(response.notes.as_deref(), Some("notes"));
    assert!(!response.deletable);
}

#[test]
fn maps_create_response() {
    let supplier = supplier();
    let response = SupplierMapper::to_create(&supplier);
    assert_eq!(response.id, supplier.id.to_string());
    assert_eq!(response.legal_name, "Supplier Corp");
    assert_eq!(response.alias, "Supplier");
    assert_eq!(response.credit_days, 0);
}
