use app::features::finance::treasury::payments::collection::domain::entity::payment_allocation::PaymentAllocation;
use app::features::finance::treasury::shared::error::FinanceError;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn create_rejects_non_positive_amount() {
    assert!(matches!(
        PaymentAllocation::create(Uuid::new_v4(), Uuid::new_v4(), Decimal::from(0), "now".into()),
        Err(FinanceError::Validation(_))
    ));
}

#[test]
fn create_builds_allocation() {
    let payment = Uuid::new_v4();
    let invoice = Uuid::new_v4();
    let allocation = PaymentAllocation::create(payment, invoice, Decimal::from(25), "now".into()).unwrap();
    assert_eq!(allocation.payment_id, payment);
    assert_eq!(allocation.invoice_id, invoice);
    assert_eq!(allocation.allocated_amount, Decimal::from(25));
    assert!(!allocation.id.is_nil());
}
