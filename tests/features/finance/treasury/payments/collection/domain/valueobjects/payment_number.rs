use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_number::PaymentNumber;

#[test]
fn formats_payment_number_with_padded_sequence() {
    assert_eq!(PaymentNumber::of(2026, 7).value(), "PAY-2026-0007");
    assert_eq!(PaymentNumber::of(2025, 1234).value(), "PAY-2025-1234");
}
