use app::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;
use app::features::finance::treasury::shared::error::FinanceError;

#[test]
fn create_starts_active_with_generated_id() {
    let method = PaymentMethod::create("PM-0001".into(), "Cash".into(), Some("Counter".into())).unwrap();
    assert!(method.is_active);
    assert_eq!(method.code, "PM-0001");
    assert_eq!(method.name, "Cash");
    assert!(!method.id.value().is_nil());
}

#[test]
fn validate_name_rejects_blank_and_too_long_names() {
    assert!(matches!(
        PaymentMethod::validate_name("   "),
        Err(FinanceError::Validation(_))
    ));
    let long = "x".repeat(101);
    assert!(matches!(
        PaymentMethod::validate_name(&long),
        Err(FinanceError::Validation(_))
    ));
    assert!(PaymentMethod::validate_name("Transfer").is_ok());
}

#[test]
fn update_validates_fields_and_toggles_active() {
    let mut method = PaymentMethod::create("PM-0001".into(), "Cash".into(), None).unwrap();
    method
        .update("Bank Transfer".into(), Some("Wire".into()), Some(false))
        .unwrap();
    assert_eq!(method.name, "Bank Transfer");
    assert!(!method.is_active);

    let error = method.update(" ".into(), None, None).unwrap_err();
    assert!(matches!(error, FinanceError::Validation(_)));
    assert_eq!(method.name, "Bank Transfer");

    let long_desc = "d".repeat(501);
    assert!(method.update("Cash".into(), Some(long_desc), None).is_err());

    method.toggle_active();
    assert!(method.is_active);
    method.toggle_active();
    assert!(!method.is_active);
}

#[test]
fn reconstitute_preserves_state() {
    let id = uuid::Uuid::new_v4();
    let method = PaymentMethod::reconstitute(
        id,
        "PM-0010".into(),
        "Card".into(),
        None,
        false,
        "2026-01-01T00:00:00".into(),
        "2026-01-02T00:00:00".into(),
    );
    assert_eq!(method.id.value(), id);
    assert!(!method.is_active);
    assert_eq!(method.updated_at, "2026-01-02T00:00:00");
}
