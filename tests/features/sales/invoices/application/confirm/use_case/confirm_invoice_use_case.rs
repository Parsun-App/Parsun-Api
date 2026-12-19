use app::features::sales::invoices::application::confirm::request::confirm_invoice_request::ConfirmInvoiceRequest;
use laravel::testing::prelude::*;
use app::features::sales::invoices::application::confirm::use_case::confirm_invoice_use_case::ConfirmInvoiceUseCase;
use app::features::sales::invoices::domain::{
    entity::{invoice::Invoice, invoice_line::InvoiceLine},
    exceptions::InvoiceError,
};
use uuid::Uuid;

use crate::invoices::domain::repository::invoice_repository::FakeInvoiceRepository;

fn draft_invoice(payment_type: &str) -> Invoice {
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
        payment_type.into(),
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
async fn confirms_cash_invoice_to_paid_and_credit_to_pending(_app: Application) {
    let cash = draft_invoice("CASH");
    let repository = FakeInvoiceRepository::with(vec![cash.clone()]);
    let response = ConfirmInvoiceUseCase::new(repository.clone())
        .execute(
            cash.id(),
            ConfirmInvoiceRequest {
                confirmation_password: None,
                use_balance: None,
                balance_amount: None,
                payment_method_id: None,
            },
            Uuid::new_v4(),
        )
        .await
        .expect("confirmed");
    assert_eq!(response.status, "PAID");
    assert_eq!(repository.stored()[0].status(), "PAID");

    let credit = draft_invoice("CREDIT");
    let repository = FakeInvoiceRepository::with(vec![credit.clone()]);
    let response = ConfirmInvoiceUseCase::new(repository)
        .execute(
            credit.id(),
            ConfirmInvoiceRequest {
                confirmation_password: None,
                use_balance: None,
                balance_amount: None,
                payment_method_id: None,
            },
            Uuid::new_v4(),
        )
        .await
        .expect("confirmed");
    assert_eq!(response.status, "PENDING_PAYMENT");
}

#[tokio::test]
async fn returns_not_found_for_missing_invoice() {
    let error = ConfirmInvoiceUseCase::new(FakeInvoiceRepository::new())
        .execute(
            Uuid::new_v4(),
            ConfirmInvoiceRequest {
                confirmation_password: None,
                use_balance: None,
                balance_amount: None,
                payment_method_id: None,
            },
            Uuid::new_v4(),
        )
        .await
        .expect_err("missing");
    assert!(matches!(error, InvoiceError::NotFound(_)));
}
