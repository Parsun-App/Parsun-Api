use app::features::portal::application::domain::entity::Payment;
use app::features::portal::application::mappers::payment_response_mapper::PaymentResponseMapper;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn maps_payment_response_and_list_response() {
    let payment = Payment {
        id: Uuid::new_v4(),
        payment_number: "PAY-2026-0001".into(),
        customer_id: Uuid::new_v4(),
        amount: Decimal::from(50),
        balance_amount: Decimal::from(20),
        payment_method_id: None,
        payment_method_name: Some("Cash".into()),
        source: "PAYMENT_METHOD".into(),
        reference_number: Some("REF".into()),
        payment_date: "2026-12-16".into(),
        notes: None,
        status: "PENDING".into(),
        applied_amount: Decimal::from(10),
        created_by: None,
        created_by_name: None,
        created_at: "2026-12-16T10:00:00".into(),
        updated_at: "2026-12-16T10:00:00".into(),
        cancelled_reason: None,
        verified_by: None,
        verified_by_name: None,
        verified_at: None,
        target_invoice_id: None,
        target_order_id: None,
        is_advance: false,
        voucher_path: Some("v.pdf".into()),
    };
    let response = PaymentResponseMapper::to_response(&payment);
    assert_eq!(response.payment_number, "PAY-2026-0001");
    assert_eq!(response.amount, 50.0);
    assert_eq!(response.balance_amount, 20.0);
    assert_eq!(response.cash_amount, 30.0);
    assert_eq!(response.applied_amount, 10.0);
    assert_eq!(response.voucher_url.as_deref(), Some("/api/files/v.pdf"));
    let list = PaymentResponseMapper::to_list_response(&payment);
    assert_eq!(list.status, "PENDING");
    assert_eq!(list.amount, 50.0);
    assert_eq!(list.balance_amount, 20.0);
    assert_eq!(list.cash_amount, 30.0);
}
