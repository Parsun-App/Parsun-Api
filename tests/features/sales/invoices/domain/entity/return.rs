use app::features::sales::invoices::domain::{
    entity::{r#return::Return, return_line::ReturnLine},
    exceptions::ReturnError,
};
use uuid::Uuid;

fn line() -> ReturnLine {
    ReturnLine::create(Uuid::new_v4(), Uuid::new_v4(), 1.0, 10.0, 10.0, Vec::new())
}

fn build(return_type: &str, reason: &str, lines: Vec<ReturnLine>) -> Result<Return, ReturnError> {
    Return::create(
        "RET-2026-0001".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        return_type.into(),
        reason.into(),
        10.0,
        Uuid::new_v4(),
        "User".into(),
        lines,
    )
}

#[test]
fn create_accepts_valid_manual_and_automatic_returns() {
    let manual = build("MANUAL", "Damaged", vec![line()]).expect("manual");
    assert_eq!(manual.return_type(), "MANUAL");
    assert_eq!(manual.reason(), "Damaged");
    assert_eq!(manual.total(), 10.0);
    assert_eq!(manual.lines().len(), 1);
    assert!(!manual.id().is_nil());

    let automatic = build("AUTOMATIC", "Cancelled", vec![line()]).expect("automatic");
    assert_eq!(automatic.return_type(), "AUTOMATIC");
}

#[test]
fn create_rejects_invalid_type_blank_reason_and_empty_lines() {
    assert!(matches!(
        build("OTHER", "Reason", vec![line()]).expect_err("type"),
        ReturnError::Validation(_)
    ));
    assert!(matches!(
        build("MANUAL", "   ", vec![line()]).expect_err("reason"),
        ReturnError::Validation(_)
    ));
    assert!(matches!(
        build("MANUAL", "Reason", Vec::new()).expect_err("lines"),
        ReturnError::Validation(_)
    ));
}

#[test]
fn reconstitute_restores_fields() {
    let id = Uuid::new_v4();
    let invoice_id = Uuid::new_v4();
    let customer_id = Uuid::new_v4();
    let created_by = Uuid::new_v4();
    let returned = Return::reconstitute(
        id,
        "RET-2026-0002".into(),
        invoice_id,
        customer_id,
        "MANUAL".into(),
        "Reason".into(),
        5.0,
        created_by,
        "User".into(),
        vec![line()],
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
        "ACTIVE".into(),
        None,
        None,
        None,
    );
    assert_eq!(returned.id(), id);
    assert_eq!(returned.return_number(), "RET-2026-0002");
    assert_eq!(returned.invoice_id(), invoice_id);
    assert_eq!(returned.customer_id(), customer_id);
    assert_eq!(returned.created_by(), created_by);
    assert_eq!(returned.created_by_name(), "User");
    assert_eq!(returned.created_at(), "2026-01-01T08:00:00");
    assert_eq!(returned.updated_at(), "2026-01-02T08:00:00");
}
