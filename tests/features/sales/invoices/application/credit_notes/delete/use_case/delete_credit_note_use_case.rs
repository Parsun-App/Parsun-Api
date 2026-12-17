use app::features::sales::invoices::application::credit_notes::delete::use_case::delete_credit_note_use_case::DeleteCreditNoteUseCase;
use app::features::sales::invoices::domain::exceptions::CreditNoteError;
use app::features::sales::invoices::infrastructure::persistence::adapters::credit_note_repository_adapter::CreditNoteRepositoryAdapter;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_confirmed_credit_invoice, create_sales_fixture, parse_uuid};
use crate::support::auth::admin_token;

#[laravel::test]
async fn deletes_credit_note_through_use_case(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id").to_owned();
    let response = app
        .post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({
            "amount": 5.0,
            "reason": "Credit"
        }))
        .await;
    response.assert_created();
    let note_id = parse_uuid(&response.json()["id"], "note id");
    let invoice_uuid = parse_uuid(&invoice["id"], "invoice id");

    DeleteCreditNoteUseCase::new(CreditNoteRepositoryAdapter::new())
        .execute(invoice_uuid, note_id)
        .await
        .expect("deleted");
    app.assert_database_missing("credit_notes", json!({ "id": note_id.to_string() }))
        .await;
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PENDING_PAYMENT" }))
        .await;

    let error = DeleteCreditNoteUseCase::new(CreditNoteRepositoryAdapter::new())
        .execute(invoice_uuid, Uuid::new_v4())
        .await
        .expect_err("missing");
    assert!(matches!(error, CreditNoteError::NotFound(_)));
}
