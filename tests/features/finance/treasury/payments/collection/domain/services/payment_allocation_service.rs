use app::features::finance::treasury::payments::collection::domain::services::payment_allocation_service::PaymentAllocationService;
use app::features::finance::treasury::payments::collection::domain::valueobjects::invoice_remaining_balance::InvoiceRemainingBalance;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn plans_oldest_invoices_first_and_skips_settled_or_zero() {
    let first = Uuid::new_v4();
    let second = Uuid::new_v4();
    let third = Uuid::new_v4();
    let balances = vec![
        InvoiceRemainingBalance::new(first, Decimal::from(50)),
        InvoiceRemainingBalance::new(second, Decimal::from(0)),
        InvoiceRemainingBalance::new(third, Decimal::from(80)),
    ];

    let plans = PaymentAllocationService::plan_oldest_first(&balances, Decimal::from(100));
    assert_eq!(plans.len(), 2);
    assert_eq!(plans[0].invoice_id, first);
    assert_eq!(plans[0].amount, Decimal::from(50));
    assert_eq!(plans[1].invoice_id, third);
    assert_eq!(plans[1].amount, Decimal::from(50));

    let empty = PaymentAllocationService::plan_oldest_first(&balances, Decimal::from(0));
    assert!(empty.is_empty());
}
