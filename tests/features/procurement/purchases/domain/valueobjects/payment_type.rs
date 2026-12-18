use app::features::procurement::purchases::domain::{
    exceptions::PurchaseError, valueobjects::payment_type::PaymentType,
};

#[test]
fn parses_case_insensitive_and_rejects_unknown() {
    assert_eq!(PaymentType::parse(" cash ").expect("cash"), PaymentType::Cash);
    assert_eq!(PaymentType::parse("CREDIT").expect("credit"), PaymentType::Credit);
    assert_eq!(PaymentType::Cash.as_str(), "CASH");
    assert_eq!(PaymentType::Credit.as_str(), "CREDIT");
    let error = PaymentType::parse("TRANSFER").expect_err("invalid");
    assert!(matches!(error, PurchaseError::Validation(_)));
}
