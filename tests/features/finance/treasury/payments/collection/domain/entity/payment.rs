use app::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use app::features::finance::treasury::shared::error::FinanceError;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn build_payment(status: PaymentStatus) -> Payment {
    Payment::create(
        "PAY-2026-0001".into(),
        Uuid::new_v4(),
        Decimal::from(100),
        Decimal::from(0),
        Some(Uuid::new_v4()),
        PaymentSource::PaymentMethod,
        Some("REF".into()),
        "2026-12-16".into(),
        Some("Note".into()),
        Some(Uuid::new_v4()),
        Some("Admin".into()),
        status,
        Some(Uuid::new_v4()),
        None,
        "2026-12-16T10:00:00".into(),
    )
    .unwrap()
}

#[test]
fn create_validates_amount_source_invoice_and_method() {
    let customer = Uuid::new_v4();
    let invoice = Uuid::new_v4();
    let err = Payment::create(
        "PAY-1".into(),
        customer,
        Decimal::from(0),
        Decimal::from(0),
        Some(Uuid::new_v4()),
        PaymentSource::PaymentMethod,
        None,
        "2026-12-16".into(),
        None,
        None,
        None,
        PaymentStatus::Pending,
        Some(invoice),
        None,
        "now".into(),
    );
    assert!(matches!(err, Err(FinanceError::Validation(_))));

    let err = Payment::create(
        "PAY-1".into(),
        customer,
        Decimal::from(10),
        Decimal::from(0),
        None,
        PaymentSource::PaymentMethod,
        None,
        "2026-12-16".into(),
        None,
        None,
        None,
        PaymentStatus::Pending,
        Some(invoice),
        None,
        "now".into(),
    );
    assert!(matches!(err, Err(FinanceError::Validation(_))));

    let err = Payment::create(
        "PAY-1".into(),
        customer,
        Decimal::from(10),
        Decimal::from(0),
        Some(Uuid::new_v4()),
        PaymentSource::PaymentMethod,
        None,
        "2026-12-16".into(),
        None,
        None,
        None,
        PaymentStatus::Pending,
        None,
        None,
        "now".into(),
    );
    assert!(matches!(err, Err(FinanceError::Validation(_))));
}

#[test]
fn apply_accumulates_and_sets_applied_status() {
    let mut payment = build_payment(PaymentStatus::Pending);
    payment.apply(Decimal::from(40), "now".into()).unwrap();
    assert_eq!(payment.applied_amount, Decimal::from(40));
    assert_eq!(payment.status, PaymentStatus::Applied);
    payment.apply(Decimal::from(60), "now2".into()).unwrap();
    assert_eq!(payment.applied_amount, Decimal::from(100));

    assert!(matches!(
        payment.apply(Decimal::from(1), "now".into()),
        Err(FinanceError::Validation(_))
    ));
    assert!(matches!(
        payment.apply(Decimal::from(0), "now".into()),
        Err(FinanceError::Validation(_))
    ));
}

#[test]
fn apply_rejects_cancelled_payments() {
    let mut payment = build_payment(PaymentStatus::Cancelled);
    assert!(matches!(
        payment.apply(Decimal::from(10), "now".into()),
        Err(FinanceError::Conflict(_))
    ));
}

#[test]
fn approve_and_reject_require_pending_status_and_reason() {
    let mut payment = build_payment(PaymentStatus::Pending);
    let user = Uuid::new_v4();
    assert!(matches!(
        payment.approve("   ", user, "Admin", "now".into()),
        Err(FinanceError::Validation(_))
    ));
    payment.approve("Verified", user, "Admin", "now".into()).unwrap();
    assert_eq!(payment.status, PaymentStatus::Applied);
    assert_eq!(payment.verified_by, Some(user));
    assert!(matches!(
        payment.approve("Again", user, "Admin", "now".into()),
        Err(FinanceError::Conflict(_))
    ));

    let mut other = build_payment(PaymentStatus::Pending);
    other.reject("Invalid reference", user, "Admin", "now".into()).unwrap();
    assert_eq!(other.status, PaymentStatus::Rejected);
    assert_eq!(other.cancelled_reason.as_deref(), Some("Invalid reference"));
    assert!(matches!(
        other.reject("Again", user, "Admin", "now".into()),
        Err(FinanceError::Conflict(_))
    ));
}

#[test]
fn with_updated_details_clones_and_updates_fields() {
    let payment = build_payment(PaymentStatus::Pending);
    let updated = payment.with_updated_details(
        Some("NEW".into()),
        "2026-12-17".into(),
        None,
        Some("Changed".into()),
        "now".into(),
        None,
    );
    assert_eq!(updated.reference_number.as_deref(), Some("NEW"));
    assert_eq!(updated.notes.as_deref(), Some("Changed"));
    assert_eq!(payment.reference_number.as_deref(), Some("REF"));
}
