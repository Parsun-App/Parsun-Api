use app::features::finance::treasury::payments::collection::application::mappers::payment_mapper::PaymentMapper;
use app::features::finance::treasury::payments::collection::domain::entity::payment::Payment;
use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_source::PaymentSource;
use app::features::finance::treasury::payments::collection::domain::valueobjects::payment_status::PaymentStatus;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn maps_payment_to_response_and_list_response() {
    let payment = Payment::create(
        "PAY-2026-0001".into(),
        Uuid::new_v4(),
        Decimal::from(100),
        Decimal::from(0),
        Some(Uuid::new_v4()),
        PaymentSource::PaymentMethod,
        Some("REF".into()),
        "2026-12-16".into(),
        Some("Note".into()),
        Some(Uuid::new_v4()),
        Some("Admin".into()),
        PaymentStatus::Applied,
        Some(Uuid::new_v4()),
        Some("vouchers/a.pdf".into()),
        "2026-12-16T10:00:00".into(),
    )
    .unwrap();
    let response = PaymentMapper::to_response(&payment);
    assert_eq!(response.payment_number, "PAY-2026-0001");
    assert_eq!(response.amount, 100.0);
    assert_eq!(response.status, "APPLIED");
    assert_eq!(response.voucher_url.as_deref(), Some("/api/files/vouchers/a.pdf"));

    let list = PaymentMapper::to_list_response(&payment);
    assert_eq!(list.payment_number, "PAY-2026-0001");
    assert_eq!(list.amount, 100.0);
    assert_eq!(list.balance_amount, 0.0);
    assert_eq!(list.cash_amount, 100.0);
    assert_eq!(list.status, "APPLIED");
}
