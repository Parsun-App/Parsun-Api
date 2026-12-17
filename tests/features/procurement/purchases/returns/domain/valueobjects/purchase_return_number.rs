use app::features::procurement::purchases::returns::domain::{
    exceptions::purchase_return_not_found_exception::PurchaseReturnError,
    valueobjects::purchase_return_number::PurchaseReturnNumber,
};

#[test]
fn validates_and_formats_return_numbers() {
    assert_eq!(
        PurchaseReturnNumber::new("PRET-2026-0001").expect("new").value(),
        "PRET-2026-0001"
    );
    assert_eq!(PurchaseReturnNumber::of(2026, 5).expect("of").value(), "PRET-2026-0005");
    assert_eq!(
        PurchaseReturnNumber::reconstitute("PRET-2026-0009".into()).value(),
        "PRET-2026-0009"
    );
    let error = PurchaseReturnNumber::new("  ").expect_err("blank");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));
    let error = PurchaseReturnNumber::of(2026, 0).expect_err("sequence");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));
}
