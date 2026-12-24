use laravel::testing::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use crate::invoices::{SalesFixture, create_confirmed_credit_invoice, create_draft_invoice, create_sales_fixture};
use crate::support::auth::{admin_token, operator_token};

async fn create_credit_note(app: &Application, _fixture: &SalesFixture, invoice: &Value, amount: f64) -> Value {
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let response = app
        .post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({
            "amount": amount,
            "reason": "Price adjustment"
        }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn requires_authentication_for_credit_note_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.post(&format!("/api/invoices/{id}/credit-notes"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/invoices/{id}/credit-notes"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/invoices/{id}/credit-notes/{id}"))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/invoices/{id}/credit-notes/{id}"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_credit_note_and_recalculates_invoice_status(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    let response = app
        .post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({
            "amount": 5.0,
            "reason": "Price adjustment"
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("amount", 5.0)
        .assert_json_path("reason", "Price adjustment")
        .assert_json_path("invoiceId", invoice_id)
        .assert_json_path("customerId", fixture.customer_id.to_string());
    let body = response.json();
    assert!(body["noteNumber"].as_str().unwrap_or("").starts_with("CN-"));
    assert!(body["customerName"].is_null());
    let note_id = body["id"].as_str().expect("note id").to_owned();

    app.assert_database_has(
        "credit_notes",
        json!({ "id": note_id, "invoice_id": invoice_id, "amount": 5 }),
    )
    .await;
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PENDING_PAYMENT" }))
        .await;

    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({
            "amount": 15.0,
            "reason": "Remaining adjustment"
        }))
        .await
        .assert_created();
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PAID" }))
        .await;

    let detail = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("creditApplied", 20.0)
        .assert_json_path("total", 0.0)
        .assert_json_count_at("notesList", 2);
}

#[laravel::test]
async fn rejects_credit_note_above_invoice_total(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .header("Accept-Language", "es")
        .json(json!({
            "amount": 25.0,
            "reason": "Above total"
        }))
        .await
        .assert_bad_request()
        .assert_header("content-language", "es")
        .assert_json_path(
            "message",
            "El monto de la nota de crédito no puede superar el total de la factura (20.00)",
        );

    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .header("Accept-Language", "en")
        .json(json!({
            "amount": 25.0,
            "reason": "Above total"
        }))
        .await
        .assert_bad_request()
        .assert_header("content-language", "en")
        .assert_json_path(
            "message",
            "Credit note amount cannot exceed the invoice total (20.00)",
        );

    let detail = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("status", "PENDING_PAYMENT")
        .assert_json_path("creditApplied", 0.0)
        .assert_json_path("total", 20.0);
}

#[laravel::test]
async fn rejects_invalid_credit_notes(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 0.0, "reason": "Invalid" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "   " }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/invoices/{}/credit-notes", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Missing invoice" }))
        .await
        .assert_not_found();
    app.post("/api/invoices/not-a-uuid/credit-notes")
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
    app.post(&format!("/api/invoices/{draft_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Cancelled invoice" }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn lists_and_gets_credit_notes(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let note = create_credit_note(&app, &fixture, &invoice, 5.0).await;
    let note_id = note["id"].as_str().expect("note id");
    let search = fixture.customer_name.replace(' ', "%20");

    app.get(&format!("/api/invoices/{invoice_id}/credit-notes?search={search}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", note_id)
        .assert_json_path("content.0.customerName", fixture.customer_name.clone())
        .assert_json_path("content.0.invoiceNumber", invoice["invoiceNumber"].clone());

    app.get(&format!(
        "/api/invoices/{invoice_id}/credit-notes?customerId={}",
        fixture.customer_id
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1);

    app.get(&format!("/api/invoices/{invoice_id}/credit-notes/{note_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", note_id)
        .assert_json_path("noteNumber", note["noteNumber"].clone())
        .assert_json_path("customerName", fixture.customer_name.clone())
        .assert_json_path("invoiceNumber", invoice["invoiceNumber"].clone());

    app.get(&format!("/api/invoices/{invoice_id}/credit-notes/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get(&format!("/api/invoices/{}/credit-notes/{note_id}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get(&format!("/api/invoices/{invoice_id}/credit-notes/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_credit_note_and_recalculates_invoice(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let note = create_credit_note(&app, &fixture, &invoice, 5.0).await;
    let note_id = note["id"].as_str().expect("note id");
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PENDING_PAYMENT" }))
        .await;

    app.delete(&format!("/api/invoices/{invoice_id}/credit-notes/{note_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("credit_notes", json!({ "id": note_id }))
        .await;
    app.assert_database_has("invoices", json!({ "id": invoice_id, "status": "PENDING_PAYMENT" }))
        .await;

    app.delete(&format!("/api/invoices/{invoice_id}/credit-notes/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete(&format!("/api/invoices/{invoice_id}/credit-notes/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn old_top_level_credit_note_routes_are_removed(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/credit-notes")
        .token(admin_token())
        .await
        .assert_not_found();
    app.post("/api/credit-notes")
        .token(admin_token())
        .json(json!({ "amount": 1.0, "reason": "Old route" }))
        .await
        .assert_not_found();
    app.get(&format!("/api/credit-notes/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete(&format!("/api/credit-notes/{id}"))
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
async fn credit_notes_follow_invoice_state_rules(app: Application) {
    let fixture = create_sales_fixture(&app).await;

    let draft = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let draft_id = draft["id"].as_str().expect("draft id");
    app.post(&format!("/api/invoices/{draft_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Draft adjustment" }))
        .await
        .assert_created();

    let pending = create_confirmed_credit_invoice(&app, &fixture).await;
    let pending_id = pending["id"].as_str().expect("pending id");
    set_invoice_status(pending_id, "PARTIALLY_PAID").await;
    app.post(&format!("/api/invoices/{pending_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Partial adjustment" }))
        .await
        .assert_created();

    let blocked = create_confirmed_credit_invoice(&app, &fixture).await;
    let blocked_id = blocked["id"].as_str().expect("blocked id");
    let note = create_credit_note(&app, &fixture, &blocked, 5.0).await;
    let note_id = note["id"].as_str().expect("note id");
    for status in ["PAID", "CANCELLED", "FULLY_RETURNED"] {
        set_invoice_status(blocked_id, status).await;
        app.post(&format!("/api/invoices/{blocked_id}/credit-notes"))
            .token(admin_token())
            .json(json!({ "amount": 5.0, "reason": "Blocked adjustment" }))
            .await
            .assert_status(409);
        app.delete(&format!("/api/invoices/{blocked_id}/credit-notes/{note_id}"))
            .token(admin_token())
            .await
            .assert_status(409);
    }
}
