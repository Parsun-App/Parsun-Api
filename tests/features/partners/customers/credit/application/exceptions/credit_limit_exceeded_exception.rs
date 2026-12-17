use app::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;

#[test]
fn maps_laravel_error_to_infrastructure() {
    let error = CreditError::from(laravel::Error::new(500, std::io::Error::other("boom")));
    assert!(matches!(error, CreditError::Infrastructure(_)));
}
