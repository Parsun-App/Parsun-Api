use app::features::procurement::purchases::domain::{
    exceptions::PurchaseError, valueobjects::purchase_number::PurchaseNumber,
};

#[test]
fn validates_and_formats_purchase_numbers() {
    let number = PurchaseNumber::new("PUR-2026-00001").expect("number");
    assert_eq!(number.value(), "PUR-2026-00001");
    assert_eq!(
        PurchaseNumber::of(2026, 7).expect("formatted").value(),
        "PUR-2026-00007"
    );
    assert_eq!(
        PurchaseNumber::reconstitute("PUR-2026-00099".into()).value(),
        "PUR-2026-00099"
    );

    let error = PurchaseNumber::new("   ").expect_err("blank");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let error = PurchaseNumber::of(2026, 0).expect_err("sequence");
    assert!(matches!(error, PurchaseError::Validation(_)));
}
