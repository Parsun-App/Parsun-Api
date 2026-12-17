use app::features::partners::customers::balance::application::mappers::balance_mapper::BalanceMapper;
use app::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use app::features::partners::customers::balance::domain::entity::customer_balance::CustomerBalance;
use app::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn maps_balance_and_empty_response() {
    let customer_id = Uuid::new_v4();
    let mut balance = CustomerBalance::create(customer_id);
    balance.add_to_balance(&Decimal::from(15i64)).expect("added");
    let response = BalanceMapper::to_response(&balance);
    assert_eq!(response.customer_id, customer_id);
    assert_eq!(response.total_balance, serde_json::json!(15));
    assert!(response.created_at.is_none());

    let empty = BalanceMapper::to_empty_response(customer_id);
    assert_eq!(empty.customer_id, customer_id);
    assert_eq!(empty.total_balance, serde_json::json!(0));
}

#[test]
fn maps_transaction_response() {
    let transaction = BalanceTransaction::create(
        Uuid::new_v4(),
        BalanceType::Payments,
        Decimal::from(10i64),
        BalanceType::Payments,
        None,
        Some("PAY-1".into()),
        None,
        Uuid::new_v4(),
    );
    let response = BalanceMapper::to_transaction_response(&transaction);
    assert_eq!(response.id, transaction.id);
    assert_eq!(response.kind, "PAYMENTS");
    assert_eq!(response.reference_type, "PAYMENTS");
    assert_eq!(response.amount, serde_json::json!(10));
    assert_eq!(response.number.as_deref(), Some("PAY-1"));
}
