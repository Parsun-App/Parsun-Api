use app::features::partners::customers::balance::domain::entity::customer_balance::{BalanceError, CustomerBalance};
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn create_starts_at_zero() {
    let customer_id = Uuid::new_v4();
    let balance = CustomerBalance::create(customer_id);
    assert_eq!(balance.customer_id, customer_id);
    assert_eq!(balance.total_balance, Decimal::from(0i64));
    assert!(balance.created_at.is_none());
    assert!(!balance.id.is_nil());
}

#[test]
fn add_to_balance_requires_positive_amount() {
    let mut balance = CustomerBalance::create(Uuid::new_v4());
    balance.add_to_balance(&Decimal::from(25i64)).expect("added");
    assert_eq!(balance.total_balance, Decimal::from(25i64));
    for amount in [Decimal::from(0i64), Decimal::from(-5i64)] {
        assert!(matches!(
            balance.add_to_balance(&amount),
            Err(BalanceError::Validation(_))
        ));
    }
    assert_eq!(balance.total_balance, Decimal::from(25i64));
}

#[test]
fn consume_from_balance_validates_amount_and_balance() {
    let mut balance = CustomerBalance::create(Uuid::new_v4());
    balance.add_to_balance(&Decimal::from(50i64)).expect("added");
    assert!(matches!(
        balance.consume_from_balance(&Decimal::from(0i64)),
        Err(BalanceError::Validation(_))
    ));
    assert!(matches!(
        balance.consume_from_balance(&Decimal::from(-1i64)),
        Err(BalanceError::Validation(_))
    ));
    assert!(matches!(
        balance.consume_from_balance(&Decimal::from(51i64)),
        Err(BalanceError::Validation(_))
    ));
    balance.consume_from_balance(&Decimal::from(20i64)).expect("consumed");
    assert_eq!(balance.total_balance, Decimal::from(30i64));
    balance
        .consume_from_balance(&Decimal::from(30i64))
        .expect("all consumed");
    assert_eq!(balance.total_balance, Decimal::from(0i64));
}
