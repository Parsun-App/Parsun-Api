use app::features::sales::invoices::debit_notes::application::create::request::create_debit_note_request::CreateDebitNoteRequest;
use app::features::sales::invoices::debit_notes::application::create::use_case::create_debit_note_use_case::CreateDebitNoteUseCase;
use app::features::sales::invoices::debit_notes::domain::exceptions::DebitNoteError;
use app::features::sales::invoices::debit_notes::infrastructure::persistence::adapters::debit_note_repository_adapter::DebitNoteRepositoryAdapter;
use laravel::testing::prelude::*;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::admin_id;

#[laravel::test]
async fn creates_debit_note_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = parse_uuid(&invoice["id"], "invoice id");

    let response = CreateDebitNoteUseCase::new(DebitNoteRepositoryAdapter::new())
        .execute(
            CreateDebitNoteRequest {
                customer_id: Some(fixture.customer_id),
                invoice_id: Some(invoice_id),
                amount: Some(5.0),
                reason: Some("Extra fee".into()),
            },
            admin_id(),
        )
        .await
        .expect("debit note");
    assert!(response.note_number.starts_with("DN-"));
    assert_eq!(response.amount, 5.0);
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id.to_string(), "status": "PENDING_PAYMENT" }),
    )
    .await;

    let error = CreateDebitNoteUseCase::new(DebitNoteRepositoryAdapter::new())
        .execute(
            CreateDebitNoteRequest {
                customer_id: Some(fixture.customer_id),
                invoice_id: Some(invoice_id),
                amount: Some(-2.0),
                reason: Some("Invalid".into()),
            },
            admin_id(),
        )
        .await
        .expect_err("invalid amount");
    assert!(matches!(error, DebitNoteError::Validation(_)));
}
