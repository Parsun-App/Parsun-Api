use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::phone_number::PhoneNumber;

#[test]
fn trims_and_rejects_blank_phone() {
    assert_eq!(PhoneNumber::new("  555 ").expect("phone").value(), "555");
    assert!(matches!(PhoneNumber::new(" "), Err(SupplierError::Validation(_))));
}
