use app::features::partners::customers::profile::domain::valueobjects::customer_code::CustomerCode;

#[test]
fn validates_positive_code() {
    assert_eq!(CustomerCode::new(5).expect("code").value(), 5);
    assert!(CustomerCode::new(0).is_err());
    assert!(CustomerCode::new(-4).is_err());
}
