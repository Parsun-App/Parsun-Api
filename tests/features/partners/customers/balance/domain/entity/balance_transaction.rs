use app::features::partners::customers::balance::domain::entity::balance_transaction::BalanceTransaction;
use app::features::partners::customers::balance::domain::valueobjects::balance_type::BalanceType;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn create_builds_transaction() {
    let customer_id = Uuid::new_v4();
    let created_by = Uuid::new_v4();
    let transaction = BalanceTransaction::create(
        customer_id,
        BalanceType::Advanced,
        Decimal::from(40i64),
        BalanceType::Advanced,
        None,
        Some("Advance".into()),
        Some("REF".into()),
        created_by,
    );
    assert_eq!(transaction.customer_id, customer_id);
    assert_eq!(transaction.kind, BalanceType::Advanced);
    assert_eq!(transaction.amount, Decimal::from(40i64));
    assert_eq!(transaction.reference_type, BalanceType::Advanced);
    assert_eq!(transaction.number.as_deref(), Some("Advance"));
    assert_eq!(transaction.reference_number.as_deref(), Some("REF"));
    assert_eq!(transaction.created_by, created_by);
    assert!(transaction.created_at.is_none());
    assert!(!transaction.id.is_nil());
}

#[test]
fn reconstitute_preserves_fields() {
    let id = Uuid::new_v4();
    let customer_id = Uuid::new_v4();
    let created_by = Uuid::new_v4();
    let transaction = BalanceTransaction::reconstitute(
        id,
        customer_id,
        BalanceType::Refund,
        Decimal::from(-10i64),
        BalanceType::Refund,
        None,
        None,
        None,
        created_by,
        Some("2026-01-01T00:00:00".into()),
    );
    assert_eq!(transaction.id, id);
    assert_eq!(transaction.kind, BalanceType::Refund);
    assert_eq!(transaction.created_at.as_deref(), Some("2026-01-01T00:00:00"));
}
