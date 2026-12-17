use app::features::sales::invoices::credit_notes::application::mappers::credit_note_mapper::CreditNoteMapper;
use app::features::sales::invoices::credit_notes::domain::entity::credit_note::{CreditNote, CreditNoteProjection};
use uuid::Uuid;

#[test]
fn maps_response_and_projection() {
    let note = CreditNote::reconstitute(
        Uuid::new_v4(),
        "CN-2026-0001".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        10.0,
        "Discount".into(),
        Uuid::new_v4(),
        "User".into(),
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
    );
    let response = CreditNoteMapper::to_response(
        &note,
        Some("Customer".into()),
        Some("J-12345678-9".into()),
        Some("INV-2026-00001".into()),
    );
    assert_eq!(response.note_number, "CN-2026-0001");
    assert_eq!(response.customer_name.as_deref(), Some("Customer"));
    assert_eq!(response.invoice_number.as_deref(), Some("INV-2026-00001"));
    assert_eq!(response.amount, 10.0);

    let projection = CreditNoteProjection {
        id: note.id(),
        note_number: note.note_number().to_owned(),
        customer_id: note.customer_id(),
        customer_name: Some("Customer".into()),
        customer_rif: Some("J-12345678-9".into()),
        invoice_id: note.invoice_id(),
        invoice_number: Some("INV-2026-00001".into()),
        amount: note.amount(),
        reason: note.reason().to_owned(),
        created_by: note.created_by(),
        created_by_name: note.created_by_name().to_owned(),
        created_at: note.created_at().to_owned(),
        updated_at: note.updated_at().to_owned(),
    };
    let mapped = CreditNoteMapper::to_projection_response(&projection);
    assert_eq!(mapped.id, note.id());
    assert_eq!(mapped.invoice_id, note.invoice_id());
}
