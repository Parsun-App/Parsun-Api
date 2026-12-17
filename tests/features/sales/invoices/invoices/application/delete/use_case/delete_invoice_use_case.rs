use app::features::sales::invoices::invoices::application::delete::use_case::delete_invoice_use_case::DeleteInvoiceUseCase;
use app::features::sales::invoices::invoices::domain::{
    entity::{invoice::Invoice, invoice_line::InvoiceLine},
    exceptions::InvoiceError,
};
use uuid::Uuid;

use crate::invoices::invoices::domain::repository::invoice_repository::FakeInvoiceRepository;

fn draft_invoice() -> Invoice {
    Invoice::create(
        "INV-2026-00001".into(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        "CREDIT".into(),
        None,
        vec![InvoiceLine::create(
            Uuid::new_v4(),
            "Product".into(),
            "P001".into(),
            1.0,
            10.0,
            Vec::new(),
        )],
        "2026-01-01".into(),
        "2026-01-01".into(),
    )
    .expect("invoice")
}

#[tokio::test]
async fn deletes_draft_invoice() {
    let invoice = draft_invoice();
    let repository = FakeInvoiceRepository::with(vec![invoice.clone()]);
    DeleteInvoiceUseCase::new(repository.clone())
        .execute(invoice.id())
        .await
        .expect("deleted");
    assert_eq!(repository.deleted_ids(), vec![invoice.id()]);
    assert!(repository.stored().is_empty());
}

#[tokio::test]
async fn rejects_non_draft_and_missing_invoice() {
    let mut confirmed = draft_invoice();
    confirmed.confirm().expect("confirm");
    let repository = FakeInvoiceRepository::with(vec![confirmed.clone()]);
    let error = DeleteInvoiceUseCase::new(repository.clone())
        .execute(confirmed.id())
        .await
        .expect_err("non draft");
    assert!(matches!(error, InvoiceError::InvalidState(_)));
    assert!(repository.deleted_ids().is_empty());

    let error = DeleteInvoiceUseCase::new(repository)
        .execute(Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, InvoiceError::NotFound(_)));
}
