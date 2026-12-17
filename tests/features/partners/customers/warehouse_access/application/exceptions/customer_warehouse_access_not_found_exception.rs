use app::features::partners::customers::warehouse_access::application::exceptions::customer_warehouse_access_not_found_exception::WarehouseAccessError;

// compile-time check that error variants exist through the module
#[test]
fn maps_laravel_error_to_infrastructure() {
    let error = WarehouseAccessError::from(laravel::Error::new(500, std::io::Error::other("boom")));
    assert!(matches!(error, WarehouseAccessError::Infrastructure(_)));
}
