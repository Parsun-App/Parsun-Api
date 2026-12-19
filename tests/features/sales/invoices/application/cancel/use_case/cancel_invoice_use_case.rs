use app::features::sales::invoices::application::cancel::request::cancel_invoice_request::CancelInvoiceRequest;
use laravel::testing::prelude::*;
use app::features::sales::invoices::application::cancel::use_case::cancel_invoice_use_case::CancelInvoiceUseCase;
use app::features::sales::invoices::domain::{
    entity::{invoice::Invoice, invoice_line::InvoiceLine},
    exceptions::InvoiceError,
};
use uuid::Uuid;

use crate::invoices::domain::repository::invoice_repository::FakeInvoiceRepository;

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

#[laravel::test]
async fn cancels_invoice_with_reason(_app: Application) {
    let invoice = draft_invoice();
    let repository = FakeInvoiceRepository::with(vec![invoice.clone()]);
    let response = CancelInvoiceUseCase::new(repository.clone())
        .execute(
            invoice.id(),
            CancelInvoiceRequest {
                reason: Some("Customer request".into()),
            },
        )
        .await
        .expect("cancelled");
    assert_eq!(response.status, "CANCELLED");
    assert_eq!(response.cancelled_reason.as_deref(), Some("Customer request"));
    assert_eq!(repository.stored()[0].status(), "CANCELLED");
}

#[tokio::test]
async fn validates_reason_and_missing_invoice() {
    let invoice = draft_invoice();
    let repository = FakeInvoiceRepository::with(vec![invoice.clone()]);
    let use_case = CancelInvoiceUseCase::new(repository);
    let blank = use_case
        .execute(
            invoice.id(),
            CancelInvoiceRequest {
                reason: Some("  ".into()),
            },
        )
        .await
        .expect_err("blank");
    assert!(matches!(blank, InvoiceError::Validation(_)));
    let missing = use_case
        .execute(
            Uuid::new_v4(),
            CancelInvoiceRequest {
                reason: Some("Missing".into()),
            },
        )
        .await
        .expect_err("missing");
    assert!(matches!(missing, InvoiceError::NotFound(_)));
}
