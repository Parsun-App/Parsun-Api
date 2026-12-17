use app::features::partners::customers::profile::domain::valueobjects::payment_type::PaymentType;

#[test]
fn formats_payment_types() {
    assert_eq!(PaymentType::Cash.as_str(), "CASH");
    assert_eq!(PaymentType::Credit.as_str(), "CREDIT");
}
