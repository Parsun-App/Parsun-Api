use app::features::procurement::purchases::returns::domain::{
    exceptions::purchase_return_not_found_exception::PurchaseReturnError,
    valueobjects::purchase_return_type::PurchaseReturnType,
};

#[test]
fn parses_case_insensitive_and_serializes() {
    assert_eq!(
        PurchaseReturnType::parse(" automatic ").expect("auto"),
        PurchaseReturnType::Automatic
    );
    assert_eq!(
        PurchaseReturnType::parse("MANUAL").expect("manual"),
        PurchaseReturnType::Manual
    );
    assert_eq!(PurchaseReturnType::Automatic.as_str(), "AUTOMATIC");
    assert_eq!(PurchaseReturnType::Manual.as_str(), "MANUAL");
    let error = PurchaseReturnType::parse("OTHER").expect_err("invalid");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));
}
