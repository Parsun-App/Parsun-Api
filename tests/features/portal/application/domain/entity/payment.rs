use app::features::portal::application::domain::entity::Payment;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[test]
fn voucher_url_prefixes_path_when_present() {
    let mut payment = Payment {
        id: Uuid::new_v4(),
        payment_number: "PAY-2026-0001".into(),
        customer_id: Uuid::new_v4(),
        amount: Decimal::from(10),
        balance_amount: Decimal::from(0),
        payment_method_id: None,
        payment_method_name: None,
        source: "PAYMENT_METHOD".into(),
        reference_number: None,
        payment_date: "2026-12-16".into(),
        notes: None,
        status: "PENDING".into(),
        applied_amount: Decimal::from(0),
        created_by: None,
        created_by_name: None,
        created_at: String::new(),
        updated_at: String::new(),
        cancelled_reason: None,
        verified_by: None,
        verified_by_name: None,
        verified_at: None,
        target_invoice_id: None,
        target_order_id: None,
        is_advance: false,
        voucher_path: Some("vouchers/a.pdf".into()),
    };
    assert_eq!(payment.voucher_url().as_deref(), Some("/api/files/vouchers/a.pdf"));
    payment.voucher_path = None;
    assert_eq!(payment.voucher_url(), None);
}
