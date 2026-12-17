use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::supplier_alias::SupplierAlias;

#[test]
fn trims_and_validates_alias() {
    assert_eq!(SupplierAlias::new("  S ").expect("alias").value(), "S");
    assert!(matches!(SupplierAlias::new(" "), Err(SupplierError::Validation(_))));
    assert!(matches!(
        SupplierAlias::new(&"x".repeat(101)),
        Err(SupplierError::Validation(_))
    ));
}
