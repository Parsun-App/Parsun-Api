use app::features::sales::invoices::debit_notes::application::mappers::debit_note_mapper::DebitNoteMapper;
use app::features::sales::invoices::debit_notes::domain::entity::debit_note::{DebitNote, DebitNoteProjection};
use uuid::Uuid;

#[test]
fn maps_response_and_projection() {
    let note = DebitNote::reconstitute(
        Uuid::new_v4(),
        "DN-2026-0001".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        12.0,
        "Fee".into(),
        Uuid::new_v4(),
        "User".into(),
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
    );
    let response = DebitNoteMapper::to_response(
        &note,
        Some("Customer".into()),
        Some("J-12345678-9".into()),
        Some("INV-2026-00001".into()),
    );
    assert_eq!(response.note_number, "DN-2026-0001");
    assert_eq!(response.customer_rif.as_deref(), Some("J-12345678-9"));
    assert_eq!(response.amount, 12.0);

    let projection = DebitNoteProjection {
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
    let mapped = DebitNoteMapper::to_projection_response(&projection);
    assert_eq!(mapped.id, note.id());
    assert_eq!(mapped.reason, "Fee");
}
