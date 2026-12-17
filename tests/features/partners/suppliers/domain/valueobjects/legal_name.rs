use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::legal_name::LegalName;

#[test]
fn trims_and_validates_length() {
    assert_eq!(LegalName::new("  Supplier  ").expect("name").value(), "Supplier");
    assert!(matches!(LegalName::new(" "), Err(SupplierError::Validation(_))));
    assert!(matches!(LegalName::new("a"), Err(SupplierError::Validation(_))));
    assert!(matches!(
        LegalName::new(&"x".repeat(201)),
        Err(SupplierError::Validation(_))
    ));
}
