use app::features::sales::invoices::debit_notes::domain::{entity::debit_note::DebitNote, exceptions::DebitNoteError};
use uuid::Uuid;

#[test]
fn create_validates_amount_and_reason() {
    let note = DebitNote::create(
        "DN-2026-0001".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        15.0,
        "Extra charge".into(),
        Uuid::new_v4(),
        "User".into(),
    )
    .expect("debit note");
    assert_eq!(note.note_number(), "DN-2026-0001");
    assert_eq!(note.amount(), 15.0);
    assert!(!note.id().is_nil());

    assert!(matches!(
        DebitNote::create(
            "DN".into(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            -1.0,
            "Charge".into(),
            Uuid::new_v4(),
            "User".into(),
        )
        .expect_err("negative"),
        DebitNoteError::Validation(_)
    ));
    assert!(matches!(
        DebitNote::create(
            "DN".into(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            5.0,
            " ".into(),
            Uuid::new_v4(),
            "User".into(),
        )
        .expect_err("blank"),
        DebitNoteError::Validation(_)
    ));
}

#[test]
fn reconstitute_restores_fields() {
    let id = Uuid::new_v4();
    let note = DebitNote::reconstitute(
        id,
        "DN-2026-0002".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        7.5,
        "Fee".into(),
        Uuid::new_v4(),
        "User".into(),
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
    );
    assert_eq!(note.id(), id);
    assert_eq!(note.note_number(), "DN-2026-0002");
    assert_eq!(note.amount(), 7.5);
    assert_eq!(note.reason(), "Fee");
    assert_eq!(note.created_by_name(), "User");
}
