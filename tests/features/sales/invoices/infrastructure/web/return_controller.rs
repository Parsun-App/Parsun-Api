use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use crate::invoices::{SalesFixture, create_confirmed_credit_invoice, create_draft_invoice, create_sales_fixture};
use crate::support::auth::{admin_id, admin_token, operator_token};

fn return_payload(fixture: &SalesFixture, invoice: &Value, quantity: f64, return_type: &str) -> Value {
    let line = &invoice["lines"][0];
    let invoice_line_id = line["id"].as_str().expect("invoice line id");
    let unit_price = line["unitPrice"].as_f64().unwrap_or(10.0);
    json!({
        "returnType": return_type,
        "reason": "Damaged goods",
        "lines": [{
            "invoiceLineId": invoice_line_id,
            "productId": fixture.product_id,
            "quantity": quantity,
            "unitPrice": unit_price,
            "subtotal": quantity * unit_price,
            "allocations": [{
                "warehouseId": fixture.warehouse_id,
                "allocated": quantity
            }]
        }]
    })
}

async fn create_manual_return(app: &Application, fixture: &SalesFixture, invoice: &Value) -> Value {
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let response = app
        .post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(fixture, invoice, 1.0, "MANUAL"))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn requires_authentication_for_return_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.post(&format!("/api/invoices/{id}/returns"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/invoices/{id}/returns"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/invoices/{id}/returns/{id}"))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/invoices/{id}/returns/{id}/cancel"))
        .json(json!({ "reason": "Test", "confirmationPassword": "x" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_manual_partial_return_and_updates_invoice(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    let response = app
        .post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await;
    response
        .assert_created()
        .assert_json_path("returnType", "MANUAL")
        .assert_json_path("reason", "Damaged goods")
        .assert_json_path("total", 10.0)
        .assert_json_path("invoiceNumber", invoice["invoiceNumber"].clone())
        .assert_json_path("customerName", fixture.customer_name.clone())
        .assert_json_count_at("lines", 1)
        .assert_json_path("lines.0.quantity", 1.0);
    let body = response.json();
    assert!(body["returnNumber"].as_str().unwrap_or("").starts_with("RET-"));
    let return_id = body["id"].as_str().expect("return id").to_owned();

    app.assert_database_has(
        "returns",
        json!({ "id": return_id, "invoice_id": invoice_id, "return_type": "MANUAL" }),
    )
    .await;
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id, "return_status": "PARTIAL", "status": "PENDING_PAYMENT" }),
    )
    .await;

    let detail = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("returnedTotal", 10.0)
        .assert_json_path("returnStatus", "PARTIAL")
        .assert_json_path("total", 10.0)
        .assert_json_count_at("returns", 1);

    let invoice_after = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await
        .json();
    app.assert_database_has(
        "invoice_lines",
        json!({
            "id": invoice_after["lines"][0]["id"].as_str().expect("line id"),
            "returned_quantity": 1
        }),
    )
    .await;
}

#[laravel::test]
async fn automatic_return_marks_invoice_fully_returned(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 2.0, "AUTOMATIC"))
        .await
        .assert_created()
        .assert_json_path("returnType", "AUTOMATIC")
        .assert_json_path("total", 20.0);

    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id, "return_status": "FULL", "status": "FULLY_RETURNED" }),
    )
    .await;

    app.put(&format!("/api/invoices/{invoice_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Should fail" }))
        .await
        .assert_status(409);

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_status(409);
}

async fn stock_quantity(warehouse_id: Uuid, product_id: Uuid) -> f64 {
    db::query!(
        "SELECT quantity::float8 AS quantity FROM warehouse_stock
         WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
    )
    .scalar::<f64>()
    .await
    .expect("stock query")
    .unwrap_or(0.0)
}

async fn create_credit_note_request(app: &Application, invoice_id: &str, amount: f64) {
    app.post(&format!("/api/invoices/{invoice_id}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": amount, "reason": "Price reduction" }))
        .await
        .assert_created();
}

#[laravel::test]
async fn full_return_after_credit_note_returns_net_amount_and_restores_stock_once(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    create_credit_note_request(&app, invoice_id, 15.0).await;
    let stock_before = stock_quantity(fixture.warehouse_id, fixture.product_id).await;

    let response = app
        .post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 2.0, "MANUAL"))
        .await;
    response.assert_created().assert_json_path("total", 5.0);

    let detail = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("status", "FULLY_RETURNED")
        .assert_json_path("returnStatus", "FULL")
        .assert_json_path("returnedTotal", 5.0)
        .assert_json_path("creditApplied", 15.0)
        .assert_json_path("total", 0.0);

    let stock_after = stock_quantity(fixture.warehouse_id, fixture.product_id).await;
    assert_eq!(stock_after, stock_before + 2.0);
}

#[laravel::test]
async fn return_and_debit_note_keep_different_balances(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_created()
        .assert_json_path("total", 10.0);

    app.post(&format!("/api/invoices/{invoice_id}/debit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 5.0, "reason": "Additional charge" }))
        .await
        .assert_created();

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_created()
        .assert_json_path("total", 10.0);

    let detail = app
        .get(&format!("/api/invoices/{invoice_id}"))
        .token(admin_token())
        .await;
    detail
        .assert_ok()
        .assert_json_path("status", "PENDING_PAYMENT")
        .assert_json_path("returnStatus", "FULL")
        .assert_json_path("returnedTotal", 20.0)
        .assert_json_path("debitApplied", 5.0)
        .assert_json_path("total", 5.0);
}

#[laravel::test]
async fn partial_return_recalculates_invoice_status_with_applied_payment(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let invoice_uuid = Uuid::parse_str(invoice_id).expect("invoice uuid");
    let payment_id = Uuid::new_v4();
    let payment_number = format!("PAY-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let customer_id = fixture.customer_id;
    let amount = laravel::numeric::Decimal::from(15i64);
    let created_by = admin_id();
    db::query!(
        "INSERT INTO payments (id, payment_number, customer_id, amount, payment_date, status,
                               target_invoice_id, applied_amount, created_by, created_by_name)
         VALUES ({payment_id}, {payment_number}, {customer_id}, {amount}, CURRENT_DATE, 'APPLIED',
                 {invoice_uuid}, {amount}, {created_by}, 'Admin')"
    )
    .insert()
    .await
    .expect("payment");
    let allocation_id = Uuid::new_v4();
    db::query!(
        "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount)
         VALUES ({allocation_id}, {payment_id}, {invoice_uuid}, {amount})"
    )
    .insert()
    .await
    .expect("allocation");

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_created();

    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_id, "status": "PAID", "return_status": "PARTIAL" }),
    )
    .await;
}

#[laravel::test]
async fn validates_return_line_values_duplicates_and_allocations(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    let mut payload = return_payload(&fixture, &invoice, 1.0, "MANUAL");
    payload["lines"][0]["productId"] = json!(Uuid::new_v4());
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    let mut payload = return_payload(&fixture, &invoice, 1.0, "MANUAL");
    payload["lines"][0]["subtotal"] = json!(999.0);
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    let mut payload = return_payload(&fixture, &invoice, 1.0, "MANUAL");
    payload["lines"][0]["allocations"][0]["allocated"] = json!(0.5);
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    let mut payload = return_payload(&fixture, &invoice, 2.0, "MANUAL");
    let duplicated = payload["lines"][0].clone();
    payload["lines"] = json!([duplicated, duplicated]);
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_status(409);
}

#[laravel::test]
async fn cancels_invoice_with_partial_return_and_restores_remaining_stock(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_created();

    app.put(&format!("/api/invoices/{invoice_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cancel after partial return" }))
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED");

    let invoice_uuid = Uuid::parse_str(invoice_id).expect("invoice uuid");
    let line_count: i64 = db::query!("SELECT COUNT(*) FROM invoice_lines WHERE invoice_id = {invoice_uuid}")
        .scalar::<i64>()
        .await
        .expect("count")
        .unwrap_or(0);
    assert_eq!(line_count, 1);
    assert_eq!(stock_quantity(fixture.warehouse_id, fixture.product_id).await, 1000.0);
}

#[laravel::test]
async fn rejects_invalid_returns(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");

    let mut payload = return_payload(&fixture, &invoice, 1.0, "MANUAL");
    payload["reason"] = json!("  ");
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    let mut payload = return_payload(&fixture, &invoice, 1.0, "MANUAL");
    payload["returnType"] = json!("OTHER");
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    app.post(&format!("/api/invoices/{}/returns", Uuid::new_v4()))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_not_found();
    app.post("/api/invoices/not-a-uuid/returns")
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 1.0, "MANUAL"))
        .await
        .assert_bad_request();

    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &invoice, 3.0, "MANUAL"))
        .await
        .assert_status(409);

    let mut payload = return_payload(&fixture, &invoice, 1.0, "MANUAL");
    payload["lines"][0]["invoiceLineId"] = json!(Uuid::new_v4());
    app.post(&format!("/api/invoices/{invoice_id}/returns"))
        .token(admin_token())
        .json(payload)
        .await
        .assert_bad_request();

    let draft = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let draft_id = draft["id"].as_str().expect("draft id");
    app.put(&format!("/api/invoices/{draft_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Cancel before return" }))
        .await
        .assert_ok();
    app.post(&format!("/api/invoices/{draft_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &draft, 1.0, "MANUAL"))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn lists_returns_with_filters(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let returned = create_manual_return(&app, &fixture, &invoice).await;
    let return_id = returned["id"].as_str().expect("return id");
    let search = fixture.customer_name.replace(' ', "%20");

    app.get(&format!("/api/invoices/{invoice_id}/returns?search={search}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", return_id)
        .assert_json_path("content.0.lineCount", 1);

    app.get(&format!("/api/invoices/{invoice_id}/returns?returnType=MANUAL"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);

    app.get(&format!("/api/invoices/{invoice_id}/returns?returnType=AUTOMATIC"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);
}

#[laravel::test]
async fn gets_return_detail_and_handles_missing_or_invalid_id(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let returned = create_manual_return(&app, &fixture, &invoice).await;
    let return_id = returned["id"].as_str().expect("return id");

    app.get(&format!("/api/invoices/{invoice_id}/returns/{return_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", return_id)
        .assert_json_path("returnNumber", returned["returnNumber"].clone())
        .assert_json_path("customerName", fixture.customer_name.clone())
        .assert_json_count_at("lines", 1);

    app.get(&format!("/api/invoices/{invoice_id}/returns/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get(&format!("/api/invoices/{}/returns/{return_id}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get(&format!("/api/invoices/{invoice_id}/returns/not-a-uuid"))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/invoices/{invoice_id}/returns/{return_id}"))
        .token(admin_token())
        .await
        .assert_ok();
}

#[laravel::test]
async fn cancels_return_and_reverts_invoice_totals(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let returned = create_manual_return(&app, &fixture, &invoice).await;
    let return_id = returned["id"].as_str().expect("return id");
    let cancel_body = json!({ "reason": "Test cancellation", "confirmationPassword": "49510561Gabriel." });

    app.put(&format!("/api/invoices/{invoice_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(cancel_body.clone())
        .await
        .assert_no_content();
    app.assert_database_has(
        "returns",
        json!({ "id": return_id, "status": "CANCELLED", "cancelled_reason": "Test cancellation" }),
    )
    .await;
    app.assert_database_has(
        "invoices",
        json!({
            "id": invoice_id,
            "returned_total": 0,
            "return_status": null,
            "status": "PENDING_PAYMENT"
        }),
    )
    .await;
    app.get(&format!("/api/invoices/{invoice_id}/returns/{return_id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("status", "CANCELLED");

    app.put(&format!("/api/invoices/{invoice_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(cancel_body)
        .await
        .assert_status(409);
    app.put(&format!("/api/invoices/{invoice_id}/returns/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "Missing", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_not_found();
    app.put(&format!("/api/invoices/{invoice_id}/returns/not-a-uuid/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Invalid", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn top_level_return_routes_are_available(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/returns").token(admin_token()).await.assert_ok();
    app.post("/api/returns")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.get(&format!("/api/returns/{id}"))
        .token(admin_token())
        .await
        .assert_not_found();
    app.put(&format!("/api/returns/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Missing", "confirmationPassword": "49510561Gabriel." }))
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
async fn returns_follow_invoice_state_rules(app: Application) {
    let fixture = create_sales_fixture(&app).await;

    let draft = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let draft_id = draft["id"].as_str().expect("draft id");
    app.post(&format!("/api/invoices/{draft_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &draft, 1.0, "MANUAL"))
        .await
        .assert_status(409);

    let partial = create_confirmed_credit_invoice(&app, &fixture).await;
    let partial_id = partial["id"].as_str().expect("partial id");
    set_invoice_status(partial_id, "PARTIALLY_PAID").await;
    app.post(&format!("/api/invoices/{partial_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &partial, 1.0, "MANUAL"))
        .await
        .assert_created();

    let paid = create_confirmed_credit_invoice(&app, &fixture).await;
    let paid_id = paid["id"].as_str().expect("paid id");
    app.post(&format!("/api/invoices/{paid_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &paid, 1.0, "MANUAL"))
        .await
        .assert_created();
    set_invoice_status(paid_id, "PAID").await;
    app.post(&format!("/api/invoices/{paid_id}/returns"))
        .token(admin_token())
        .json(return_payload(&fixture, &paid, 1.0, "MANUAL"))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn cancelling_returns_works_and_requires_reason_and_password(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_confirmed_credit_invoice(&app, &fixture).await;
    let invoice_id = invoice["id"].as_str().expect("invoice id");
    let returned = create_manual_return(&app, &fixture, &invoice).await;
    let return_id = returned["id"].as_str().expect("return id");

    app.put(&format!("/api/invoices/{invoice_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "   ", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/invoices/{invoice_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Valid", "confirmationPassword": "wrong" }))
        .await
        .assert_bad_request();
    set_invoice_status(invoice_id, "FULLY_RETURNED").await;
    app.put(&format!("/api/invoices/{invoice_id}/returns/{return_id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Valid", "confirmationPassword": "49510561Gabriel." }))
        .await
        .assert_no_content();
}
