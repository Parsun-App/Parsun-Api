use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;

#[test]
fn parses_case_insensitive_statuses_and_rejects_unknown() {
    assert_eq!(PaymentStatus::parse("pending"), Some(PaymentStatus::Pending));
    assert_eq!(PaymentStatus::parse("APPLIED"), Some(PaymentStatus::Applied));
    assert_eq!(PaymentStatus::parse("cancelled"), Some(PaymentStatus::Cancelled));
    assert_eq!(PaymentStatus::parse("REJECTED"), Some(PaymentStatus::Rejected));
    assert_eq!(PaymentStatus::parse("Refund"), Some(PaymentStatus::Refund));
    assert_eq!(PaymentStatus::parse("bogus"), None);
    assert_eq!(PaymentStatus::Refund.as_str(), "REFUND");
}
