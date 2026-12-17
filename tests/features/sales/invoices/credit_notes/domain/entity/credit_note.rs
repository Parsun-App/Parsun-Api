use app::features::sales::invoices::credit_notes::domain::{entity::credit_note::CreditNote, exceptions::CreditNoteError};
use uuid::Uuid;

#[test]
fn create_validates_amount_and_reason() {
    let result = CreditNote::create(
        "CN-2026-0001".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        10.0,
        "Discount".into(),
        Uuid::new_v4(),
        "User".into(),
    );
    let note = result.expect("credit note");
    assert_eq!(note.note_number(), "CN-2026-0001");
    assert_eq!(note.amount(), 10.0);
    assert_eq!(note.reason(), "Discount");
    assert!(!note.id().is_nil());

    let zero = CreditNote::create(
        "CN".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        0.0,
        "Discount".into(),
        Uuid::new_v4(),
        "User".into(),
    )
    .expect_err("zero amount");
    assert!(matches!(zero, CreditNoteError::Validation(_)));

    let blank = CreditNote::create(
        "CN".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        5.0,
        "  ".into(),
        Uuid::new_v4(),
        "User".into(),
    )
    .expect_err("blank reason");
    assert!(matches!(blank, CreditNoteError::Validation(_)));
}

#[test]
fn reconstitute_restores_fields() {
    let id = Uuid::new_v4();
    let customer_id = Uuid::new_v4();
    let invoice_id = Uuid::new_v4();
    let created_by = Uuid::new_v4();
    let note = CreditNote::reconstitute(
        id,
        "CN-2026-0002".into(),
        customer_id,
        invoice_id,
        12.5,
        "Adjustment".into(),
        created_by,
        "User".into(),
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
    );
    assert_eq!(note.id(), id);
    assert_eq!(note.customer_id(), customer_id);
    assert_eq!(note.invoice_id(), invoice_id);
    assert_eq!(note.created_by(), created_by);
    assert_eq!(note.created_by_name(), "User");
    assert_eq!(note.created_at(), "2026-01-01T08:00:00");
    assert_eq!(note.updated_at(), "2026-01-02T08:00:00");
}
