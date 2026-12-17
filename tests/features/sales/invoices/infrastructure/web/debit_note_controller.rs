use laravel::testing::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use crate::invoices::{SalesFixture, create_confirmed_credit_invoice, create_draft_invoice, create_sales_fixture};
use crate::support::auth::{admin_token, operator_token};

async fn create_debit_note(app: &Application, _fixture: &SalesFixture, invoice: &Value, amount: f64) -> Value {
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let response = app
        .post(&format!("/api/invoices/{invoice_id}/debit-notes"))
        .token(admin_token())
        .json(json!({
            "amount": amount,
            "reason": "Additional charge"
        }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn requires_authentication_for_debit_note_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.post(&format!("/api/invoices/{id}/debit-notes"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/invoices/{id}/debit-notes"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/invoices/{id}/debit-notes/{id}"))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/invoices/{id}/debit-notes/{id}"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_debit_note_and_updates_invoice_detail(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    let response = app
        .post(&format!("/api/invoices/{invoice_id}/debit-notes"))
        .token(admin_token())
        .json(json!({
            "amount": 7.0,
            "reason": "Additional charge"
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("amount", 7.0)
        .assert_json_path("invoiceId", invoice_id)
        .assert_json_path("customerId", fixture.customer_id.to_string());
    let body = response.json();
    assert!(body["noteNumber"].as_str().unwrap_or("").starts_with("DN-"));
    let note_id = body["id"].as_str().expect("note id").to_owned();

    app.assert_database_has(
        "debit_notes",
        json!({ "id": note_id, "invoice_id": invoice_id, "amount": 7 }),
    )
    .await;
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PENDING_PAYMENT" }))
        .await;

    let detail = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("debitApplied", 7.0)
        .assert_json_path("total", 27.0)
        .assert_json_count_at("notesList", 1);
}

#[laravel::test]
async fn rejects_invalid_debit_notes(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    app.post(&format!("/api/invoices/{invoice_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": -1.0, "reason": "Invalid" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/invoices/{invoice_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": " " }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/invoices/{}/debit-notes", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Missing invoice" }))
        .await
        .assert_not_found();
    app.post("/api/invoices/not-a-uuid/debit-notes")
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Invalid invoice" }))
        .await
        .assert_bad_request();

    let draft = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let draft_id = draft["id"].as_str().expect("draft id");
    app.put(&format!("/api/invoices/{draft_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cancel" }))
        .await
        .assert_ok();
    app.post(&format!("/api/invoices/{draft_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Cancelled invoice" }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn lists_and_gets_debit_notes(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let note = create_debit_note(&app, &fixture, &invoice, 7.0).await;
    let note_id = note["id"].as_str().expect("note id");
    let search = fixture.customer_name.replace(' ', "%20");

    app.get(&format!("/api/invoices/{invoice_id}/debit-notes?search={search}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", note_id)
        .assert_json_path("content.0.customerName", fixture.customer_name.clone())
        .assert_json_path("content.0.invoiceNumber", invoice["invoiceNumber"].clone());

    app.get(&format!(
        "/api/invoices/{invoice_id}/debit-notes?customerId={}",
        fixture.customer_id
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1);

    app.get(&format!("/api/invoices/{invoice_id}/debit-notes/{note_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", note_id)
        .assert_json_path("noteNumber", note["noteNumber"].clone())
        .assert_json_path("customerName", fixture.customer_name.clone())
        .assert_json_path("invoiceNumber", invoice["invoiceNumber"].clone());

    app.get(&format!(
        "/api/invoices/{invoice_id}/debit-notes/{}",
        Uuid::new_v4()
    ))
    .token(admin_token())
    .await
    .assert_not_found();
    app.get(&format!(
        "/api/invoices/{}/debit-notes/{note_id}",
        Uuid::new_v4()
    ))
    .token(admin_token())
    .await
    .assert_not_found();
    app.get(&format!("/api/invoices/{invoice_id}/debit-notes/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_debit_note_and_recalculates_invoice(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let note = create_debit_note(&app, &fixture, &invoice, 7.0).await;
    let note_id = note["id"].as_str().expect("note id");

    app.delete(&format!("/api/invoices/{invoice_id}/debit-notes/{note_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("debit_notes", json!({ "id": note_id }))
        .await;
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PENDING_PAYMENT" }))
        .await;

    app.delete(&format!(
        "/api/invoices/{invoice_id}/debit-notes/{}",
        Uuid::new_v4()
    ))
    .token(admin_token())
    .await
    .assert_not_found();
    app.delete(&format!("/api/invoices/{invoice_id}/debit-notes/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn old_top_level_debit_note_routes_are_removed(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/debit-notes")
        .token(admin_token())
        .await
        .assert_not_found();
    app.post("/api/debit-notes")
        .token(admin_token())
        .json(json!({ "amount": 1.0, "reason": "Old route" }))
        .await
        .assert_not_found();
    app.get(&format!("/api/debit-notes/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete(&format!("/api/debit-notes/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();
}

async fn set_invoice_status(invoice_id: &str, status: &str) {
    let id = Uuid::parse_str(invoice_id).expect("invoice uuid");
    laravel::db::query!("UPDATE invoices SET status = {status} WHERE id = {id}")
        .update()
        .await
        .expect("update invoice status");
}

#[laravel::test]
async fn debit_notes_follow_invoice_state_rules(app: Application) {
    let fixture = create_sales_fixture(&app).await;

    let draft = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let draft_id = draft["id"].as_str().expect("draft id");
    app.post(&format!("/api/invoices/{draft_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Draft charge" }))
        .await
        .assert_created();

    let pending = create_confirmed_credit_invoice(&app, &fixture).await;
    let pending_id = pending["id"].as_str().expect("pending id");
    set_invoice_status(pending_id, "PARTIALLY_PAID").await;
    app.post(&format!("/api/invoices/{pending_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Partial charge" }))
        .await
        .assert_created();

    let blocked = create_confirmed_credit_invoice(&app, &fixture).await;
    let blocked_id = blocked["id"].as_str().expect("blocked id");
    let note = create_debit_note(&app, &fixture, &blocked, 5.0).await;
    let note_id = note["id"].as_str().expect("note id");
    for status in ["PAID", "CANCELLED", "FULLY_RETURNED"] {
        set_invoice_status(blocked_id, status).await;
        app.post(&format!("/api/invoices/{blocked_id}/debit-notes"))
            .token(admin_token())
            .json(json!({ "amount": 5.0, "reason": "Blocked charge" }))
            .await
            .assert_status(409);
        app.delete(&format!("/api/invoices/{blocked_id}/debit-notes/{note_id}"))
            .token(admin_token())
            .await
            .assert_status(409);
    }
}
