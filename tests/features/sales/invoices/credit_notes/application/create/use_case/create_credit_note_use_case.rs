use app::features::sales::invoices::credit_notes::application::create::request::create_credit_note_request::CreateCreditNoteRequest;
use app::features::sales::invoices::credit_notes::application::create::use_case::create_credit_note_use_case::CreateCreditNoteUseCase;
use app::features::sales::invoices::credit_notes::domain::exceptions::CreditNoteError;
use app::features::sales::invoices::credit_notes::infrastructure::persistence::adapters::credit_note_repository_adapter::CreditNoteRepositoryAdapter;
use laravel::testing::prelude::*;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::admin_id;

#[laravel::test]
async fn creates_credit_note_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = parse_uuid(&invoice["id"], "invoice id");

    let response = CreateCreditNoteUseCase::new(CreditNoteRepositoryAdapter::new())
        .execute(
            CreateCreditNoteRequest {
                customer_id: Some(fixture.customer_id),
                invoice_id: Some(invoice_id),
                amount: Some(20.0),
                reason: Some("Full credit".into()),
            },
            admin_id(),
        )
        .await
        .expect("credit note");
    assert!(response.note_number.starts_with("CN-"));
    assert_eq!(response.amount, 20.0);
    assert_eq!(response.reason, "Full credit");
    app.assert_database_has("invoices", json!({ "id": invoice_id.to_string(), "status": "PAID" }))
        .await;

    let error = CreateCreditNoteUseCase::new(CreditNoteRepositoryAdapter::new())
        .execute(
            CreateCreditNoteRequest {
                customer_id: Some(fixture.customer_id),
                invoice_id: Some(invoice_id),
                amount: Some(0.0),
                reason: Some("Invalid".into()),
            },
            admin_id(),
        )
        .await
        .expect_err("invalid amount");
    assert!(matches!(error, CreditNoteError::Validation(_)));
}
