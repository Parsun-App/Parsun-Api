use app::features::partners::suppliers::application::exceptions::supplier_not_found_exception::SupplierError;

#[test]
fn maps_laravel_error_to_infrastructure() {
    let error = SupplierError::from(laravel::Error::new(500, std::io::Error::other("boom")));
    assert!(matches!(error, SupplierError::Infrastructure(_)));
}
