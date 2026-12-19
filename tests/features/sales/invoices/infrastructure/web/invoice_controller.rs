use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::invoices::{create_draft_invoice, create_invoice_payload, create_order, create_quote, create_sales_fixture};
use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_for_every_invoice_endpoint(app: Application) {
    let id = Uuid::new_v4();
    app.post("/api/invoices").json(json!({})).await.assert_unauthorized();
    app.get("/api/invoices").await.assert_unauthorized();
    app.get(&format!("/api/invoices/{id}")).await.assert_unauthorized();
    app.put(&format!("/api/invoices/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/invoices/{id}/confirm"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/invoices/{id}/cancel"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/invoices/{id}/duplicate"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/invoices/{id}")).await.assert_unauthorized();
}

#[laravel::test]
async fn creates_direct_invoice_and_persists_lines(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let payload = create_invoice_payload(&fixture, "CREDIT", 2.0, 10.0);

    let response = app.post("/api/invoices").token(admin_token()).json(payload).await;

    response
        .assert_created()
        .assert_json_path("status", "DRAFT")
        .assert_json_path("statusLabel", "Borrador")
        .assert_json_path("customerId", fixture.customer_id.to_string())
        .assert_json_path("customerName", fixture.customer_name.clone())
        .assert_json_path("customerRif", fixture.customer_rif.clone())
        .assert_json_path("paymentType", "CREDIT")
        .assert_json_path("subtotal", 20.0)
        .assert_json_path("total", 20.0)
        .assert_json_path("notes", "Fixture invoice")
        .assert_json_count_at("lines", 1);
    let body = response.json();
    let id = body["id"].as_str().expect("invoice id").to_owned();
    let number = body["invoiceNumber"].as_str().expect("invoice number");
    assert!(number.starts_with("INV-"));
    assert_eq!(body["lines"][0]["productId"], fixture.product_id.to_string());
    assert_eq!(body["lines"][0]["quantity"], 2.0);
    assert_eq!(body["lines"][0]["lineTotal"], 20.0);
    assert_eq!(
        body["lines"][0]["warehouseAllocations"][0]["warehouseId"],
        fixture.warehouse_id.to_string()
    );

    app.assert_database_has(
        "invoices",
        json!({
            "id": id.clone(),
            "invoice_number": number,
            "customer_id": fixture.customer_id.to_string(),
            "status": "DRAFT",
            "payment_type": "CREDIT"
        }),
    )
    .await;
    app.assert_database_has(
        "invoice_lines",
        json!({ "invoice_id": id, "product_id": fixture.product_id.to_string() }),
    )
    .await;
}

#[laravel::test]
async fn creates_invoice_from_confirmed_order_and_confirms_it(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let order = create_order(&app, &fixture, true).await;
    let order_id = order["id"].as_str().expect("order id");
    let order_number = order["orderNumber"].as_str().expect("order number");

    let response = app
        .post("/api/invoices")
        .token(admin_token())
        .json(json!({ "orderId": order_id, "paymentType": "CASH" }))
        .await;

    response
        .assert_created()
        .assert_json_path("orderId", order_id)
        .assert_json_path("orderNumber", order_number)
        .assert_json_path("status", "PAID")
        .assert_json_path("subtotal", 36.0)
        .assert_json_count_at("lines", 1);
    let invoice_id = response.json()["id"].as_str().expect("invoice id").to_owned();
    app.assert_database_has(
        "invoice_order_links",
        json!({ "invoice_id": invoice_id, "order_id": order_id }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invoice_creation_from_unconfirmed_order(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let order = create_order(&app, &fixture, false).await;
    let order_id = order["id"].as_str().expect("order id");

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({ "orderId": order_id, "paymentType": "CASH" }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn creates_invoice_linked_to_draft_quote(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let quote = create_quote(&app, &fixture).await;
    let quote_id = quote["id"].as_str().expect("quote id");

    let mut payload = create_invoice_payload(&fixture, "CREDIT", 1.0, 15.0);
    payload["quoteIds"] = json!([quote_id]);

    let response = app.post("/api/invoices").token(admin_token()).json(payload).await;
    response.assert_created().assert_json_path("status", "DRAFT");
    let invoice_id = response.json()["id"].as_str().expect("invoice id").to_owned();
    app.assert_database_has(
        "invoice_quote_links",
        json!({ "invoice_id": invoice_id, "quote_id": quote_id }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_create_invoice_payloads(app: Application) {
    let fixture = create_sales_fixture(&app).await;

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({ "customerId": fixture.customer_id, "paymentType": "BITCOIN" }))
        .await
        .assert_bad_request();

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({
            "customerId": fixture.customer_id,
            "paymentType": "CASH",
            "lines": []
        }))
        .await
        .assert_bad_request();

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({
            "customerId": Uuid::new_v4(),
            "paymentType": "CASH",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 1.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({
            "customerId": fixture.customer_id,
            "paymentType": "CASH",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 0.0,
                "unitPrice": 1.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({
            "customerId": fixture.customer_id,
            "paymentType": "CASH",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 1.0,
                "warehouseAllocations": []
            }]
        }))
        .await
        .assert_bad_request();

    app.post("/api/invoices")
        .token(admin_token())
        .json(json!({
            "customerId": fixture.customer_id,
            "paymentType": "CASH",
            "lines": [{
                "productId": Uuid::new_v4(),
                "quantity": 1.0,
                "unitPrice": 1.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_invoices_with_filters_and_actions(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let draft = create_draft_invoice(&app, &fixture, "CASH").await;
    let draft_id = draft["id"].as_str().expect("draft id");
    let search = fixture.customer_name.replace(' ', "%20");

    app.get(&format!("/api/invoices?search={search}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_count_at("content", 1)
        .assert_json_path("content.0.id", draft_id)
        .assert_json_path("content.0.status", "DRAFT")
        .assert_json_path("content.0.lineCount", 1);

    app.put(&format!("/api/invoices/{draft_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    app.get(&format!("/api/invoices?search={search}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.status", "PAID");
    app.get(&format!(
        "/api/invoices?search={search}&status[]=DRAFT&status[]=PENDING_PAYMENT&status[]=PARTIALLY_PAID"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 0);
    app.get(&format!("/api/invoices?search={search}&status[]=ALL"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
    let another = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let another_id = another["id"].as_str().expect("another id");
    app.get(&format!("/api/invoices?search={search}&action=EDIT"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", another_id);
    app.get("/api/invoices?action=UNKNOWN")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!(
        "/api/invoices?search={search}&paymentType=CREDIT&page=0&size=5"
    ))
    .token(admin_token())
    .await
    .assert_ok();
}

#[laravel::test]
async fn gets_invoice_detail_and_rejects_missing_or_invalid_ids(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CASH").await;
    let id = invoice["id"].as_str().expect("invoice id");

    app.get(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("id", id)
        .assert_json_path("invoiceNumber", invoice["invoiceNumber"].clone())
        .assert_json_count_at("lines", 1)
        .assert_json_count_at("notesList", 0)
        .assert_json_count_at("returns", 0);

    app.get(&format!("/api/invoices/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/invoices/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .await
        .assert_ok();
}

#[laravel::test]
async fn updates_draft_invoice_lines_and_dates(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = invoice["id"].as_str().expect("invoice id");

    let response = app
        .put(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .json(json!({
            "paymentType": "cash",
            "notes": "Updated notes",
            "issueDate": "2026-05-01",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 3.0,
                "unitPrice": 5.0,
                "warehouseAllocations": [{
                    "warehouseId": fixture.warehouse_id,
                    "allocated": 3.0
                }]
            }]
        }))
        .await;

    response
        .assert_ok()
        .assert_json_path("paymentType", "CASH")
        .assert_json_path("notes", "Updated notes")
        .assert_json_path("subtotal", 15.0)
        .assert_json_path("issueDate", "2026-05-01")
        .assert_json_path("dueDate", "2026-05-31");

    app.assert_database_has(
        "invoices",
        json!({ "id": id, "payment_type": "CASH", "status": "DRAFT" }),
    )
    .await;
}

#[laravel::test]
async fn rejects_invalid_invoice_updates(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = invoice["id"].as_str().expect("invoice id");

    app.put(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH", "lines": [] }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .json(json!({ "lines": [] }))
        .await
        .assert_bad_request();
    app.put(&format!("/api/invoices/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "paymentType": "CASH", "lines": [] }))
        .await
        .assert_not_found();
    app.put("/api/invoices/not-a-uuid")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();

    app.put(&format!("/api/invoices/{id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    app.put(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .json(json!({
            "paymentType": "CASH",
            "lines": [{
                "productId": fixture.product_id,
                "quantity": 1.0,
                "unitPrice": 1.0,
                "warehouseAllocations": [{ "warehouseId": fixture.warehouse_id, "allocated": 1.0 }]
            }]
        }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn duplicates_invoice_for_same_or_different_customer(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = invoice["id"].as_str().expect("invoice id");

    let copy = app
        .post(&format!("/api/invoices/{id}/duplicate"))
        .token(admin_token())
        .json(json!({}))
        .await;
    copy.assert_created()
        .assert_json_path("status", "DRAFT")
        .assert_json_path("customerId", fixture.customer_id.to_string())
        .assert_json_count_at("lines", 1)
        .assert_json_path("subtotal", 20.0);
    assert_ne!(copy.json()["invoiceNumber"], invoice["invoiceNumber"]);

    let other = create_sales_fixture(&app).await;
    app.post(&format!("/api/invoices/{id}/duplicate"))
        .token(admin_token())
        .json(json!({ "customerId": other.customer_id }))
        .await
        .assert_created()
        .assert_json_path("customerId", other.customer_id.to_string())
        .assert_json_path("customerName", other.customer_name.clone());

    app.post(&format!("/api/invoices/{}/duplicate", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_not_found();
    app.post("/api/invoices/not-a-uuid/duplicate")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post(&format!("/api/invoices/{id}/duplicate"))
        .token(admin_token())
        .json(json!({ "customerId": Uuid::new_v4() }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn confirms_invoice_according_to_payment_type(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let cash = create_draft_invoice(&app, &fixture, "CASH").await;
    let cash_id = cash["id"].as_str().expect("cash id");
    app.put(&format!("/api/invoices/{cash_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", "PAID")
        .assert_json_path("statusLabel", "Pagada");
    app.put(&format!("/api/invoices/{cash_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_status(409);

    let credit = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let credit_id = credit["id"].as_str().expect("credit id");
    app.put(&format!("/api/invoices/{credit_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", "PENDING_PAYMENT")
        .assert_json_path("statusLabel", "Pendiente de Pago");

    app.put(&format!("/api/invoices/{}/confirm", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_not_found();
    app.put("/api/invoices/not-a-uuid/confirm")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn cancels_invoice_and_validates_reason_and_state(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let invoice = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let id = invoice["id"].as_str().expect("invoice id");

    app.put(&format!("/api/invoices/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "   " }))
        .await
        .assert_bad_request();

    let cancelled = app
        .put(&format!("/api/invoices/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Customer requested" }))
        .await;
    cancelled
        .assert_ok()
        .assert_json_path("status", "CANCELLED")
        .assert_json_path("cancelledReason", "Customer requested");
    assert!(cancelled.json()["cancelledAt"].is_string());
    app.assert_database_has(
        "invoices",
        json!({ "id": id, "status": "CANCELLED", "cancelled_reason": "Customer requested" }),
    )
    .await;

    app.put(&format!("/api/invoices/{id}/cancel"))
        .token(admin_token())
        .json(json!({ "reason": "Again" }))
        .await
        .assert_status(409);
    app.put(&format!("/api/invoices/{}/cancel", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "Missing" }))
        .await
        .assert_not_found();
    app.put("/api/invoices/not-a-uuid/cancel")
        .token(admin_token())
        .json(json!({ "reason": "Invalid" }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn deletes_only_draft_invoices(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let draft = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let draft_id = draft["id"].as_str().expect("draft id");

    app.delete(&format!("/api/invoices/{draft_id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.assert_database_missing("invoices", json!({ "id": draft_id })).await;

    let confirmed = create_draft_invoice(&app, &fixture, "CREDIT").await;
    let confirmed_id = confirmed["id"].as_str().expect("confirmed id");
    app.put(&format!("/api/invoices/{confirmed_id}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();
    app.delete(&format!("/api/invoices/{confirmed_id}"))
        .token(admin_token())
        .await
        .assert_status(409);

    app.delete(&format!("/api/invoices/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
    app.delete("/api/invoices/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn admin_can_create_and_read_invoices(app: Application) {
    let fixture = create_sales_fixture(&app).await;
    let response = app
        .post("/api/invoices")
        .token(admin_token())
        .json(create_invoice_payload(&fixture, "CASH", 1.0, 8.0))
        .await;
    response
        .assert_created()
        .assert_json_path("createdBy", crate::support::auth::admin_id().to_string());
    let id = response.json()["id"].as_str().expect("invoice id").to_owned();
    app.get(&format!("/api/invoices/{id}"))
        .token(admin_token())
        .await
        .assert_ok();
}
