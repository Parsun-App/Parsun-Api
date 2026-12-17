use app::features::finance::treasury::payments::payable::domain::entity::supplier_payment_allocation::SupplierPaymentAllocation;
use app::features::finance::treasury::shared::error::FinanceError;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn create_validates_allocation_amount() {
    assert!(matches!(
        SupplierPaymentAllocation::create(Uuid::new_v4(), Uuid::new_v4(), Decimal::from(-5), "now".into()),
        Err(FinanceError::Validation(_))
    ));
    let allocation =
        SupplierPaymentAllocation::create(Uuid::new_v4(), Uuid::new_v4(), Decimal::from(10), "now".into()).unwrap();
    assert_eq!(allocation.allocated_amount, Decimal::from(10));
}
