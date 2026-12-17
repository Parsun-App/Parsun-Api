use app::features::finance::treasury::shared::error::{FinanceError, parse_uuid};
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn finance_error_maps_to_expected_http_status() {
    assert_eq!(FinanceError::validation("bad").into_http().status(), 400);
    assert_eq!(FinanceError::not_found("missing").into_http().status(), 404);
    assert_eq!(FinanceError::conflict("dup").into_http().status(), 409);
    assert_eq!(FinanceError::Infrastructure("db".into()).into_http().status(), 500);
}

#[test]
fn parse_uuid_reports_validation_error_for_invalid_input() {
    let id = Uuid::new_v4();
    assert_eq!(parse_uuid(&id.to_string()).expect("uuid"), id);
    assert!(matches!(parse_uuid("not-a-uuid"), Err(FinanceError::Validation(_))));
}

#[test]
fn require_positive_amount_rejects_missing_zero_and_negative_values() {
    use app::features::finance::treasury::shared::utils::require_positive_amount;
    assert!(matches!(
        require_positive_amount(None, "Amount"),
        Err(FinanceError::Validation(_))
    ));
    assert!(matches!(
        require_positive_amount(Some(Decimal::from(0)), "Amount"),
        Err(FinanceError::Validation(_))
    ));
    assert!(matches!(
        require_positive_amount(Some(Decimal::from(-1)), "Amount"),
        Err(FinanceError::Validation(_))
    ));
    assert_eq!(
        require_positive_amount(Some(Decimal::from(5)), "Amount").unwrap(),
        Decimal::from(5)
    );
}
