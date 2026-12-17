use app::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_status::SupplierPaymentStatus;

#[test]
fn parses_supplier_payment_status_and_source() {
    use app::features::finance::treasury::payments::payable::domain::valueobjects::supplier_payment_source::SupplierPaymentSource;
    assert_eq!(
        SupplierPaymentStatus::parse("applied"),
        Some(SupplierPaymentStatus::Applied)
    );
    assert_eq!(SupplierPaymentStatus::parse("bad"), None);
    assert_eq!(SupplierPaymentStatus::Refund.as_str(), "REFUND");
    assert_eq!(
        SupplierPaymentSource::parse("SUPPLIER_BALANCE"),
        SupplierPaymentSource::SupplierBalance
    );
    assert_eq!(SupplierPaymentSource::parse("x"), SupplierPaymentSource::PaymentMethod);
    assert_eq!(SupplierPaymentSource::SupplierBalance.as_str(), "SUPPLIER_BALANCE");
}
