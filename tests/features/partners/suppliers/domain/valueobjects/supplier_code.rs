use app::features::partners::suppliers::domain::valueobjects::supplier_code::SupplierCode;

#[test]
fn validates_positive_code() {
    assert_eq!(SupplierCode::new(3).expect("code").value(), 3);
    assert!(SupplierCode::new(0).is_err());
    assert!(SupplierCode::new(-1).is_err());
}
