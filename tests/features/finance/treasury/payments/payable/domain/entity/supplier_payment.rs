use app::features::finance::treasury::payments::payable::domain::entity::supplier_payment::SupplierPayment;
use app::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_status::SupplierPaymentStatus;
use app::features::finance::treasury::shared::error::FinanceError;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn build(status: SupplierPaymentStatus) -> SupplierPayment {
    SupplierPayment::create(
        "SPAY-2026-0001".into(),
        Uuid::new_v4(),
        Decimal::from(100),
        Some(Uuid::new_v4()),
        Some("REF".into()),
        "2026-12-16".into(),
        None,
        Some(Uuid::new_v4()),
        Some("Admin".into()),
        status,
        None,
        "now".into(),
    )
    .unwrap()
}

#[test]
fn create_rejects_non_positive_amount() {
    assert!(matches!(
        SupplierPayment::create(
            "SPAY-1".into(),
            Uuid::new_v4(),
            Decimal::from(0),
            None,
            None,
            "2026-12-16".into(),
            None,
            None,
            None,
            SupplierPaymentStatus::Pending,
            None,
            "now".into()
        ),
        Err(FinanceError::Validation(_))
    ));
}

#[test]
fn apply_approve_and_reject_follow_pending_rules() {
    let mut payment = build(SupplierPaymentStatus::Pending);
    payment.apply(Decimal::from(30), "now".into()).unwrap();
    assert_eq!(payment.status, SupplierPaymentStatus::Applied);
    assert_eq!(payment.applied_amount, Decimal::from(30));
    assert!(payment.apply(Decimal::from(80), "now".into()).is_err());

    let mut pending = build(SupplierPaymentStatus::Pending);
    let user = Uuid::new_v4();
    assert!(pending.approve("", user, "Admin", "now".into()).is_err());
    pending.approve("ok", user, "Admin", "now".into()).unwrap();
    assert_eq!(pending.status, SupplierPaymentStatus::Applied);
    assert!(matches!(
        pending.approve("ok", user, "Admin", "now".into()),
        Err(FinanceError::Conflict(_))
    ));

    let mut reject = build(SupplierPaymentStatus::Pending);
    reject.reject("no", user, "Admin", "now".into()).unwrap();
    assert_eq!(reject.status, SupplierPaymentStatus::Rejected);
    assert_eq!(reject.cancelled_reason.as_deref(), Some("no"));
}

#[test]
fn apply_rejects_cancelled_supplier_payment() {
    let mut payment = build(SupplierPaymentStatus::Cancelled);
    assert!(matches!(
        payment.apply(Decimal::from(1), "now".into()),
        Err(FinanceError::Conflict(_))
    ));
}
