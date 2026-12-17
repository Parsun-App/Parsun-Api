use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;

#[test]
fn parses_and_formats_payment_source() {
    assert_eq!(PaymentSource::PaymentMethod.as_str(), "PAYMENT_METHOD");
    assert_eq!(PaymentSource::CustomerBalance.as_str(), "CUSTOMER_BALANCE");
    assert_eq!(PaymentSource::parse("CUSTOMER_BALANCE"), PaymentSource::CustomerBalance);
    assert_eq!(PaymentSource::parse("other"), PaymentSource::PaymentMethod);
}
