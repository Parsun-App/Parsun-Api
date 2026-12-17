use app::features::partners::customers::profile::application::exceptions::customer_not_found_exception::CustomerError;

#[test]
fn maps_laravel_error_to_infrastructure() {
    let error = CustomerError::from(laravel::Error::new(500, std::io::Error::other("boom")));
    assert!(matches!(error, CustomerError::Infrastructure(_)));
}
