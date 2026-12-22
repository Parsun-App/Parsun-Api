use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::treasury::infrastructure::web::{
    add_stock, create_customer, create_invoice, create_payment, create_payment_method, create_product, create_warehouse,
};

async fn payment_fixture(app: &Application) -> (Uuid, Uuid, Uuid, Uuid, Uuid) {
    let warehouse = create_warehouse(app, "Pay").await;
    let product = create_product(app, "PayProduct").await;
    add_stock(app, warehouse, product, 20.0).await;
    let (customer, _) = create_customer(app, "PayCustomer", false, warehouse).await;
    let invoice = create_invoice(app, customer, product, warehouse, 2.0, 50.0).await;
    let method = create_payment_method(app, &unique_name("PayMethod")).await;
    (warehouse, product, customer, invoice, method)
}

#[laravel::test]
async fn requires_authentication_for_payment_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/payments").await.assert_unauthorized();
    app.post("/api/payments").json(json!({})).await.assert_unauthorized();
    app.get(&format!("/api/payments/{id}")).await.assert_unauthorized();
    app.post(&format!("/api/payments/{id}/approve"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/payments/{id}/reject"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.put(&format!("/api/payments/{id}"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/payments/{id}")).await.assert_unauthorized();
    app.post(&format!("/api/payments/invoices/{id}/pay"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/payments/customers/{id}/pay-all"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/payments/customers/{id}/pay-partial"))
        .json(json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_payment_and_persists_pending_status(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let payment = create_payment(&app, customer, invoice, Some(method), 60.0, "PENDING").await;
    assert_eq!(payment["status"], "PENDING");
    assert_eq!(payment["customerId"], customer.to_string());
    assert_eq!(payment["targetInvoiceId"], invoice.to_string());
    assert_eq!(payment["amount"], 60.0);
    let id = payment["id"].as_str().unwrap().to_owned();
    app.assert_database_has("payments", json!({ "id": id, "status": "PENDING", "amount": "60.00" }))
        .await;
}

#[laravel::test]
async fn creates_single_pending_payment_for_multiple_invoices_and_approves_allocations(app: Application) {
    let warehouse = create_warehouse(&app, "MultiPay").await;
    let product = create_product(&app, "MultiPayProduct").await;
    add_stock(&app, warehouse, product, 20.0).await;
    let (customer, _) = create_customer(&app, "MultiPayCustomer", false, warehouse).await;
    let invoice_one = create_invoice(&app, customer, product, warehouse, 2.0, 50.0).await;
    let invoice_two = create_invoice(&app, customer, product, warehouse, 2.0, 50.0).await;
    let method = create_payment_method(&app, &unique_name("MultiPayPM")).await;

    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer,
            "status": "PENDING",
            "amount": 75.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "targets": [
                { "invoiceId": invoice_one, "amount": 50.0 },
                { "invoiceId": invoice_two, "amount": 20.0 }
            ]
        }))
        .await
        .assert_bad_request();

    let response = app
        .post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer,
            "status": "PENDING",
            "amount": 75.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "BATCH-1",
            "notes": "Pago multiple",
            "targets": [
                { "invoiceId": invoice_one, "amount": 40.0 },
                { "invoiceId": invoice_two, "amount": 35.0 }
            ]
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 75.0)
        .assert_json_path("targetInvoiceId", invoice_one.to_string());
    let payment_id = response.json()["id"].as_str().unwrap().to_owned();

    app.get(&format!("/api/payments?customerId={customer}&status=PENDING"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", payment_id.clone())
        .assert_json_path("content.0.amount", 75.0);

    let pending = app
        .get("/api/receivables/payments/pending?page=0&size=50")
        .token(operator_token())
        .await;
    pending.assert_ok();
    let pending_item = pending
        .json()
        .get("content")
        .and_then(|value| value.as_array())
        .and_then(|items| items.iter().find(|item| item["id"] == payment_id))
        .cloned()
        .expect("pending payment should be listed");
    assert_eq!(pending_item["invoiceCount"], 2);
    assert!(pending_item["invoiceNumber"].is_null());
    assert_eq!(pending_item["referenceNumber"], "BATCH-1");
    assert_eq!(pending_item["notes"], "Pago multiple");
    assert_eq!(pending_item["amount"], 75.0);
    assert!(pending_item["customerName"].as_str().is_some_and(|v| !v.is_empty()));
    assert!(
        pending_item["paymentMethodName"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
    assert!(pending_item["paymentDate"].as_str().is_some());
    assert!(pending_item["createdByName"].as_str().is_some_and(|v| !v.is_empty()));

    let invoices = app
        .get(&format!("/api/receivables/customers/{customer}/invoices"))
        .token(operator_token())
        .await;
    invoices.assert_ok();
    let content = invoices.json()["content"].as_array().unwrap().clone();
    let one = content
        .iter()
        .find(|item| item["invoiceId"] == invoice_one.to_string())
        .unwrap();
    assert_eq!(one["realBalance"], 60.0);
    assert_eq!(one["displayStatus"], "PARTIAL_PENDING_APPROVAL");
    assert_eq!(one["pendingPayment"]["amount"], 40.0);
    let two = content
        .iter()
        .find(|item| item["invoiceId"] == invoice_two.to_string())
        .unwrap();
    assert_eq!(two["realBalance"], 65.0);
    assert_eq!(two["pendingPayment"]["amount"], 35.0);

    app.post(&format!("/api/payments/{payment_id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Verified batch transfer" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED")
        .assert_json_path("appliedAmount", 75.0);

    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_one.to_string(), "status": "PARTIALLY_PAID" }),
    )
    .await;
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice_two.to_string(), "status": "PARTIALLY_PAID" }),
    )
    .await;
    app.assert_database_has(
        "payment_allocations",
        json!({
            "payment_id": payment_id,
            "invoice_id": invoice_one.to_string(),
            "allocated_amount": "40.00"
        }),
    )
    .await;
    app.assert_database_has(
        "payment_allocations",
        json!({
            "payment_id": payment_id,
            "invoice_id": invoice_two.to_string(),
            "allocated_amount": "35.00"
        }),
    )
    .await;
}

#[laravel::test]
async fn validates_create_payment_required_fields_and_relations(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let (other_customer, _) =
        create_customer(&app, "OtherPayCustomer", false, create_warehouse(&app, "Other").await).await;

    app.post("/api/payments")
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": Uuid::new_v4(), "status": "PENDING", "amount": 10.0,
            "paymentMethodId": method, "paymentDate": "2026-12-16", "targetInvoiceId": invoice
        }))
        .await
        .assert_bad_request();
    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer, "status": "PENDING", "amount": 10.0,
            "paymentMethodId": method, "paymentDate": "2026-12-16", "targetInvoiceId": Uuid::new_v4()
        }))
        .await
        .assert_bad_request();
    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": other_customer, "status": "PENDING", "amount": 10.0,
            "paymentMethodId": method, "paymentDate": "2026-12-16", "targetInvoiceId": invoice
        }))
        .await
        .assert_bad_request();
    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer, "status": "INVALID", "amount": 10.0,
            "paymentMethodId": method, "paymentDate": "2026-12-16", "targetInvoiceId": invoice
        }))
        .await
        .assert_bad_request();
    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer, "status": "PENDING", "amount": 0.0,
            "paymentMethodId": method, "paymentDate": "2026-12-16", "targetInvoiceId": invoice
        }))
        .await
        .assert_bad_request();
    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer, "status": "PENDING", "amount": 10.0,
            "paymentDate": "2026-12-16", "targetInvoiceId": invoice
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_and_gets_payments_with_filters(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let payment = create_payment(&app, customer, invoice, Some(method), 35.0, "PENDING").await;
    let id = payment["id"].as_str().unwrap().to_owned();

    app.get(&format!("/api/payments?customerId={customer}&status=PENDING"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", id.clone());

    app.get(&format!("/api/payments/{id}"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("id", id)
        .assert_json_path("status", "PENDING");

    app.get(&format!("/api/payments/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/payments/not-a-uuid")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn allows_paying_remaining_balance_while_partial_validation_payment_exists(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let pending = create_payment(&app, customer, invoice, Some(method), 30.0, "PENDING").await;
    let pending_id = pending["id"].as_str().unwrap().to_owned();

    let invoices = app
        .get(&format!("/api/receivables/customers/{customer}/invoices"))
        .token(operator_token())
        .await;
    invoices.assert_ok();
    let item = &invoices.json()["content"][0];
    assert_eq!(item["realBalance"], 70.0);
    assert_eq!(item["displayStatus"], "PARTIAL_PENDING_APPROVAL");

    app.post(&format!("/api/payments/customers/{customer}/pay-partial"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "amount": 70.0,
            "referenceNumber": "REMAINING-70"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED");
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice.to_string(), "status": "PARTIALLY_PAID" }),
    )
    .await;

    app.post(&format!("/api/payments/{pending_id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Validated remaining" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED");
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;
}

#[laravel::test]
async fn accepts_additional_validation_payment_for_remaining_amount(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let first = create_payment(&app, customer, invoice, Some(method), 30.0, "PENDING").await;
    let first_id = first["id"].as_str().unwrap().to_owned();

    let second = app
        .post("/api/payments")
        .token(operator_token())
        .json(json!({
            "customerId": customer,
            "status": "PENDING",
            "amount": 70.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "REMAINING-VALIDATION",
            "targets": [{ "invoiceId": invoice, "amount": 70.0 }]
        }))
        .await;
    second
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 70.0);
    let second_id = second.json()["id"].as_str().unwrap().to_owned();

    let pending = app
        .get("/api/receivables/payments/pending?page=0&size=50")
        .token(operator_token())
        .await;
    pending.assert_ok();
    let matching = pending.json()["content"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["customerId"] == customer.to_string())
        .count();
    assert_eq!(matching, 2);

    let invoices = app
        .get(&format!("/api/receivables/customers/{customer}/invoices"))
        .token(operator_token())
        .await;
    invoices.assert_ok();
    let item = &invoices.json()["content"][0];
    assert_eq!(item["realBalance"], 0.0);
    assert_eq!(item["displayStatus"], "PENDING_APPROVAL");

    for id in [first_id, second_id] {
        app.post(&format!("/api/payments/{id}/approve"))
            .token(admin_token())
            .json(json!({ "reason": "Validated" }))
            .await
            .assert_ok();
    }
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;
}

#[laravel::test]
async fn approves_pending_payment_and_marks_invoice_paid(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let payment = create_payment(&app, customer, invoice, Some(method), 100.0, "PENDING").await;
    let id = payment["id"].as_str().unwrap();

    app.post(&format!("/api/payments/{id}/approve"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/{id}/reject"))
        .token(admin_token())
        .json(json!({ "reason": " " }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/payments/{id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Verified transfer" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED")
        .assert_json_path("appliedAmount", 100.0)
        .assert_json_path("verifiedByName", "gabriel@gmail.com");

    app.assert_database_has("payments", json!({ "id": id, "status": "APPLIED" }))
        .await;
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;

    app.post(&format!("/api/payments/{id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Again" }))
        .await
        .assert_status(409);
    app.post(&format!("/api/payments/{}/approve", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "reason": "Missing" }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn rejects_pending_payment_and_records_reason(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let payment = create_payment(&app, customer, invoice, Some(method), 40.0, "PENDING").await;
    let id = payment["id"].as_str().unwrap();

    app.post(&format!("/api/payments/{id}/reject"))
        .token(admin_token())
        .json(json!({ "reason": "Invalid receipt" }))
        .await
        .assert_ok()
        .assert_json_path("status", "REJECTED")
        .assert_json_path("cancelledReason", "Invalid receipt");

    app.assert_database_has("payments", json!({ "id": id, "status": "REJECTED" }))
        .await;
    app.post(&format!("/api/payments/{id}/reject"))
        .token(admin_token())
        .json(json!({ "reason": "Again" }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn updates_and_deletes_payment(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let payment = create_payment(&app, customer, invoice, Some(method), 20.0, "PENDING").await;
    let id = payment["id"].as_str().unwrap();

    app.put(&format!("/api/payments/{id}"))
        .token(admin_token())
        .json(json!({ "referenceNumber": "UPDATED-REF", "notes": "Changed", "paymentDate": "2026-12-17" }))
        .await
        .assert_ok()
        .assert_json_path("referenceNumber", "UPDATED-REF")
        .assert_json_path("notes", "Changed")
        .assert_json_path("paymentDate", "2026-12-17");

    app.put(&format!("/api/payments/{}", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "notes": "Missing" }))
        .await
        .assert_bad_request();

    app.delete(&format!("/api/payments/{id}"))
        .token(admin_token())
        .await
        .assert_no_content();
    app.get(&format!("/api/payments/{id}"))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.delete(&format!("/api/payments/{id}"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn pays_invoice_fully_and_marks_it_paid(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;

    app.post(&format!("/api/payments/invoices/{}/pay", Uuid::new_v4()))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({ "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method, "paymentDate": "2026-12-16", "amount": 0.0 }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "INV-PAY-1"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED")
        .assert_json_path("requiresValidation", true);

    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;
    app.assert_database_has(
        "payments",
        json!({ "customer_id": customer.to_string(), "status": "APPLIED" }),
    )
    .await;
}

#[laravel::test]
async fn pays_all_and_partial_customer_debt_with_validation(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;

    app.post(&format!("/api/payments/customers/{}/pay-all", Uuid::new_v4()))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/customers/{customer}/pay-all"))
        .token(operator_token())
        .json(json!({ "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/customers/{customer}/pay-all"))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/payments/customers/{customer}/pay-all"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "ALL-1"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED");
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;

    // A second pay-all against a customer without debt is rejected.
    app.post(&format!("/api/payments/customers/{customer}/pay-all"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "ALL-2"
        }))
        .await
        .assert_bad_request();

    // Partial payment on a fresh invoice.
    let invoice2 = create_invoice(&app, customer, _p, _w, 2.0, 50.0).await;
    app.post(&format!("/api/payments/customers/{customer}/pay-partial"))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method, "paymentDate": "2026-12-16", "amount": 0.0 }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/customers/{customer}/pay-partial"))
        .token(operator_token())
        .json(json!({ "paymentMethodId": method, "paymentDate": "2026-12-16", "amount": 500.0 }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/payments/customers/{customer}/pay-partial"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "amount": 25.0,
            "referenceNumber": "PARTIAL-1"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED");
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice2.to_string(), "status": "PARTIALLY_PAID" }),
    )
    .await;
}

#[laravel::test]
async fn pay_partial_across_multiple_invoices_creates_single_payment_with_targets(app: Application) {
    let (warehouse, product, customer, _invoice, method) = payment_fixture(&app).await;
    let invoice_one = _invoice;
    let invoice_two = create_invoice(&app, customer, product, warehouse, 2.0, 50.0).await;

    app.post(&format!("/api/payments/customers/{customer}/pay-partial"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "amount": 150.0,
            "referenceNumber": "PARTIAL-MULTI"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED");

    let payment_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payments
         WHERE customer_id = {customer} AND status = 'APPLIED'"
    )
    .scalar::<i64>()
    .await
    .expect("payment count")
    .unwrap_or(0);
    assert_eq!(payment_count, 1);

    let target_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payment_targets pt
         JOIN payments p ON p.id = pt.payment_id
         WHERE p.customer_id = {customer}"
    )
    .scalar::<i64>()
    .await
    .expect("target count")
    .unwrap_or(0);
    assert_eq!(target_count, 2);

    let paid_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM invoices WHERE customer_id = {customer} AND status = 'PAID'"
    )
    .scalar::<i64>()
    .await
    .expect("paid count")
    .unwrap_or(0);
    let partial_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM invoices WHERE customer_id = {customer} AND status = 'PARTIALLY_PAID'"
    )
    .scalar::<i64>()
    .await
    .expect("partial count")
    .unwrap_or(0);
    assert_eq!(paid_count, 1);
    assert_eq!(partial_count, 1);
    assert_ne!(invoice_one, invoice_two);
}

#[laravel::test]
async fn pays_partial_customer_debt_with_customer_balance(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;

    app.post(&format!("/api/customers/{customer}/balance/advance"))
        .token(admin_token())
        .json(json!({
            "amount": 30.0,
            "paymentMethodId": method,
            "notes": "Advance fixture"
        }))
        .await
        .assert_created()
        .assert_json_path("totalBalance", 30.0);

    app.post(&format!("/api/payments/customers/{customer}/pay-partial"))
        .token(admin_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "amount": 50.0,
            "referenceNumber": "PARTIAL-BALANCE",
            "useBalance": true,
            "balanceAmount": 20.0
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED");

    let payment_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payments WHERE customer_id = {customer} AND amount = 50.00"
    )
    .scalar::<i64>()
    .await
    .expect("payment count")
    .unwrap_or(0);
    assert_eq!(payment_count, 1);
    app.assert_database_has(
        "payments",
        json!({
            "customer_id": customer.to_string(),
            "amount": "50.00",
            "balance_amount": "20.00",
            "source": "PAYMENT_METHOD",
            "status": "APPLIED"
        }),
    )
    .await;
    app.assert_database_has(
        "payment_allocations",
        json!({ "invoice_id": invoice.to_string(), "allocated_amount": "50.00" }),
    )
    .await;

    app.get(&format!("/api/customers/{customer}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalBalance", 10.0);
    app.assert_database_has(
        "invoices",
        json!({ "id": invoice.to_string(), "status": "PARTIALLY_PAID" }),
    )
    .await;
}

#[laravel::test]
async fn creates_single_pending_mixed_payment_and_consumes_balance_on_approval(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    app.post(&format!("/api/customers/{customer}/balance/advance"))
        .token(admin_token())
        .json(json!({ "amount": 40.0, "paymentMethodId": method, "notes": "Mixed advance" }))
        .await
        .assert_created();

    let response = app
        .post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer,
            "status": "PENDING",
            "amount": 100.0,
            "balanceAmount": 40.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "MIXED-VALIDATION",
            "targetInvoiceId": invoice
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 100.0)
        .assert_json_path("balanceAmount", 40.0)
        .assert_json_path("cashAmount", 60.0);
    let payment_id = response.json()["id"].as_str().expect("payment id").to_owned();

    let payment_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payments WHERE customer_id = {customer} AND status = 'PENDING'"
    )
    .scalar::<i64>()
    .await
    .expect("payment count")
    .unwrap_or(0);
    assert_eq!(payment_count, 1);

    app.get("/api/receivables/payments/pending?page=0&size=50")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", payment_id.clone())
        .assert_json_path("content.0.amount", 100.0)
        .assert_json_path("content.0.balanceAmount", 40.0)
        .assert_json_path("content.0.cashAmount", 60.0);

    app.get(&format!("/api/customers/{customer}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalBalance", 40.0);

    app.post(&format!("/api/payments/{payment_id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Mixed validated" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED")
        .assert_json_path("balanceAmount", 40.0)
        .assert_json_path("cashAmount", 60.0);

    app.get(&format!("/api/customers/{customer}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalBalance", 0.0);
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;
    app.assert_database_has(
        "payment_allocations",
        json!({ "payment_id": payment_id, "invoice_id": invoice.to_string(), "allocated_amount": "100.00" }),
    )
    .await;
}

#[laravel::test]
async fn rejecting_mixed_payment_keeps_customer_balance_and_validates_availability(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    app.post(&format!("/api/customers/{customer}/balance/advance"))
        .token(admin_token())
        .json(json!({ "amount": 20.0, "paymentMethodId": method, "notes": "Reject advance" }))
        .await
        .assert_created();

    app.post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer,
            "status": "PENDING",
            "amount": 50.0,
            "balanceAmount": 30.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "TOO-MUCH-BALANCE",
            "targetInvoiceId": invoice
        }))
        .await
        .assert_bad_request();

    let response = app
        .post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer,
            "status": "PENDING",
            "amount": 50.0,
            "balanceAmount": 20.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "REJECT-MIXED",
            "targetInvoiceId": invoice
        }))
        .await;
    response.assert_created();
    let payment_id = response.json()["id"].as_str().expect("payment id").to_owned();

    app.post(&format!("/api/payments/{payment_id}/reject"))
        .token(admin_token())
        .json(json!({ "reason": "Invalid mixed proof" }))
        .await
        .assert_ok()
        .assert_json_path("status", "REJECTED");

    app.get(&format!("/api/customers/{customer}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalBalance", 20.0);
    assert_eq!(
        laravel::db::query!("SELECT COUNT(*) FROM payment_allocations WHERE payment_id = {payment_id}")
            .scalar::<i64>()
            .await
            .expect("allocation count")
            .unwrap_or(0),
        0
    );
}

#[laravel::test]
async fn pays_invoice_with_multiple_payment_splits_and_persists_breakdown(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    app.post(&format!("/api/customers/{customer}/balance/advance"))
        .token(admin_token())
        .json(json!({ "amount": 30.0, "paymentMethodId": method, "notes": "Split advance" }))
        .await
        .assert_created();

    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": null, "amount": 30.0 },
                { "paymentMethodId": method, "amount": 60.0 }
            ]
        }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": null, "amount": 30.0 },
                { "paymentMethodId": method, "amount": 40.0, "referenceNumber": "FIN-REF-1" },
                { "paymentMethodId": method, "amount": 30.0, "referenceNumber": "FIN-REF-2" }
            ]
        }))
        .await
        .assert_created()
        .assert_json_path("status", "APPLIED");

    let split_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payment_splits ps
         JOIN payments p ON p.id = ps.payment_id
         WHERE p.customer_id = {customer} AND p.amount = 100.00"
    )
    .scalar::<i64>()
    .await
    .expect("split count")
    .unwrap_or(0);
    assert_eq!(split_count, 3);

    app.get(&format!("/api/customers/{customer}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalBalance", 0.0);
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;
}

#[laravel::test]
async fn pays_invoice_with_multipart_split_voucher_from_finance_form(app: Application) {
    let (_w, _p, customer, invoice, method) = payment_fixture(&app).await;
    let _disk = laravel::storage::fake("uploads").expect("fake storage");
    let response = app
        .post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .form(&[
            ("paymentDate", "2026-12-21"),
            ("paymentSplits[0][paymentMethodId]", &method.to_string()),
            ("paymentSplits[0][amount]", "60"),
            ("paymentSplits[0][referenceNumber]", "FIN-FORM-1"),
            ("paymentSplits[1][paymentMethodId]", &method.to_string()),
            ("paymentSplits[1][amount]", "40"),
            ("paymentSplits[1][voucherIndex]", "0"),
        ])
        .attach(
            "justificantes[]",
            laravel::http::client::Attachment::from_data(vec![1u8, 2, 3], "voucher.pdf")
                .mime("application/pdf"),
        )
        .await;
    response.assert_created().assert_json_path("status", "APPLIED");
    let split_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payment_splits ps
         JOIN payments p ON p.id = ps.payment_id
         WHERE p.customer_id = {customer} AND p.amount = 100.00"
    )
    .scalar::<i64>()
    .await
    .expect("split count")
    .unwrap_or(0);
    assert_eq!(split_count, 2);
    app.assert_database_has("invoices", json!({ "id": invoice.to_string(), "status": "PAID" }))
        .await;
}
