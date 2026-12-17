use app::features::partners::suppliers::domain::entity::supplier::SupplierError;
use app::features::partners::suppliers::domain::valueobjects::credit_days::CreditDays;

#[test]
fn accepts_boundaries_and_rejects_out_of_range() {
    assert_eq!(CreditDays::new(0).expect("0").value(), 0);
    assert_eq!(CreditDays::new(365).expect("365").value(), 365);
    assert!(matches!(CreditDays::new(-1), Err(SupplierError::Validation(_))));
    assert!(matches!(CreditDays::new(366), Err(SupplierError::Validation(_))));
}
