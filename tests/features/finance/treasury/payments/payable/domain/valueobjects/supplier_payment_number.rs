use app::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_number::SupplierPaymentNumber;

#[test]
fn formats_supplier_payment_number() {
    assert_eq!(SupplierPaymentNumber::of(2026, 3).value(), "SPAY-2026-0003");
}
