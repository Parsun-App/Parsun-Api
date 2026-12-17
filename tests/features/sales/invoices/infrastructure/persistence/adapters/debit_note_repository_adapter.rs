use app::features::sales::invoices::domain::{
    entity::debit_note::{DebitNote, DebitNoteListFilters},
    repository::debit_note_repository::DebitNoteRepository,
};
use app::features::sales::invoices::infrastructure::persistence::adapters::debit_note_repository_adapter::DebitNoteRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_draft_invoice, create_sales_fixture};
use crate::support::auth::admin_id;

#[laravel::test]
async fn saves_reads_lists_and_deletes_debit_note(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let invoice_id = crate::invoices::parse_uuid(&invoice["id"], "invoice id");
    let repository = DebitNoteRepositoryAdapter::new();

    let note = DebitNote::create(
        "DN-ADAPTER-0001".into(),
        fixture.customer_id,
        invoice_id,
        6.0,
        "Adapter debit".into(),
        admin_id(),
        "Gabriel Administrator".into(),
    )
    .expect("debit note");
    let saved = repository.save(&note).await.expect("saved");
    assert_eq!(saved.id(), note.id());

    let found = repository.find_by_id(note.id()).await.expect("query").expect("found");
    assert_eq!(found.note_number(), "DN-ADAPTER-0001");
    assert_eq!(found.amount(), 6.0);

    let filters = DebitNoteListFilters {
        date_from: None,
        date_to: None,
        customer_id: Some(fixture.customer_id),
        invoice_id: Some(invoice_id),
        search: Some("DN-ADAPTER".into()),
        page: 0,
        size: 10,
        order_by: "createdAt".into(),
        order_dir: "desc".into(),
    };
    let (rows, total) = repository.find_page(&filters).await.expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows[0].id, note.id());
    assert_eq!(
        rows[0].invoice_number.as_deref(),
        Some(invoice["invoiceNumber"].as_str().unwrap())
    );

    repository.delete(note.id()).await.expect("delete");
    assert!(repository.find_by_id(note.id()).await.expect("query").is_none());
}

#[laravel::test]
async fn generates_increasing_debit_note_sequences(_app: Application) {
    let repository = DebitNoteRepositoryAdapter::new();
    let year = 2400 + (Uuid::new_v4().as_u128() % 500) as i32;
    let first = repository.next_sequence_for_year(year).await.expect("first");
    let second = repository.next_sequence_for_year(year).await.expect("second");
    assert_eq!(second, first + 1);
}
