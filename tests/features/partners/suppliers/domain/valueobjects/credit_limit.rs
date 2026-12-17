use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::credit_limit::CreditLimit;
use laravel::numeric::Decimal;

#[test]
fn accepts_non_negative_and_rejects_negative() {
    assert_eq!(
        CreditLimit::new(Decimal::from(0i64)).expect("0").value(),
        Decimal::from(0i64)
    );
    assert_eq!(
        CreditLimit::new(Decimal::from(10i64)).expect("10").value(),
        Decimal::from(10i64)
    );
    assert!(matches!(
        CreditLimit::new(Decimal::from(-1i64)),
        Err(SupplierError::Validation(_))
    ));
}
