use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::{
    create_customer, create_finance_payment, create_invoice, create_warehouse, login_customer, portal_fixture,
};
use crate::support::auth::admin_token;

#[laravel::test]
async fn payment_endpoints_require_portal_customer(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/portal/payments").await.assert_unauthorized();
    app.get("/api/portal/payments/summary").await.assert_unauthorized();
    app.post("/api/portal/payments/register")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/portal/payments/{id}"))
        .await
        .assert_unauthorized();
    app.get("/api/portal/payment-methods").await.assert_unauthorized();
    app.post(&format!("/api/portal/invoices/{id}/pay"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post("/api/portal/debt/pay")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post("/api/portal/debt/pay-partial")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.get("/api/portal/payments")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn lists_payment_methods_and_existing_finance_payment_with_ownership(app: Application) {
    let fixture = portal_fixture(&app, "Payments").await;
    let payment = create_finance_payment(
        &app,
        fixture.customer,
        fixture.invoice,
        Some(fixture.payment_method),
        40.0,
        "PENDING",
    )
    .await;
    let payment_id = payment["id"].as_str().unwrap().to_owned();

    let methods = app
        .get("/api/portal/payment-methods")
        .token(fixture.token.clone())
        .await;
    methods.assert_ok();
    assert!(
        methods
            .json()
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["id"] == fixture.payment_method.to_string())
    );

    let list = app.get("/api/portal/payments").token(fixture.token.clone()).await;
    list.assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", payment_id.clone());

    let summary = app
        .get("/api/portal/payments/summary")
        .token(fixture.token.clone())
        .await;
    summary.assert_ok().assert_json_path("pendingTotal", 40.0);

    let pending = app
        .get(&format!(
            "/api/portal/payments/pending-check?invoiceId={}",
            fixture.invoice
        ))
        .token(fixture.token.clone())
        .await;
    pending.assert_ok();
    assert_eq!(pending.json().as_array().unwrap().len(), 1);

    app.get(&format!("/api/portal/payments/{payment_id}"))
        .token(fixture.token.clone())
        .await
        .assert_ok()
        .assert_json_path("id", payment_id.clone());
    app.get(&format!("/api/portal/payments/{}", Uuid::new_v4()))
        .token(fixture.token.clone())
        .await
        .assert_bad_request();

    let warehouse = create_warehouse(&app, "PayOther").await;
    let (_other, other_rif) = create_customer(&app, "PayOtherCustomer", true, &[warehouse]).await;
    let session = login_customer(&app, &other_rif).await;
    let other_token = session["accessToken"].as_str().unwrap().to_owned();
    app.get(&format!("/api/portal/payments/{payment_id}"))
        .token(other_token)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn registers_pending_payment_and_validates_fields(app: Application) {
    let fixture = portal_fixture(&app, "Register").await;
    app.post("/api/portal/payments/register")
        .token(fixture.token.clone())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post("/api/portal/payments/register")
        .token(fixture.token.clone())
        .json(json!({
            "invoiceId": fixture.invoice,
            "amount": 20.0,
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "REF-1"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 20.0);

    app.get("/api/portal/payments/pending-check")
        .token(fixture.token)
        .await
        .assert_ok()
        .assert_json_count_at("", 1);
}

#[laravel::test]
async fn next_payment_number_starts_after_highest_existing_number(app: Application) {
    let fixture = portal_fixture(&app, "HighPaymentNumber").await;
    let existing_id = Uuid::new_v4();
    let existing_number = "PAY-2026-9999";
    let customer_id = fixture.customer;
    let invoice_id = fixture.invoice;
    laravel::db::query!(
        "INSERT INTO payments (id, payment_number, customer_id, amount, source, payment_date, status, target_invoice_id)
         VALUES ({existing_id}, {existing_number}, {customer_id}, 1.0, 'PAYMENT_METHOD', CURRENT_DATE, 'APPLIED', {invoice_id})"
    )
    .insert()
    .await
    .expect("existing payment");

    app.post("/api/portal/payments/register")
        .token(fixture.token.clone())
        .json(json!({
            "invoiceId": fixture.invoice,
            "amount": 20.0,
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "REF-HIGH"
        }))
        .await
        .assert_created()
        .assert_json_path("paymentNumber", "PAY-2026-10000");
}

#[laravel::test]
async fn pays_invoice_and_debt_with_ownership_and_validation(app: Application) {
    let fixture = portal_fixture(&app, "PayFlow").await;

    app.post(&format!("/api/portal/invoices/{}/pay", Uuid::new_v4()))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 10.0, "paymentMethodId": fixture.payment_method, "paymentDate": "2026-12-16"
        }))
        .await
        .assert_not_found();
    app.post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({ "amount": 0.0, "paymentMethodId": fixture.payment_method, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 30.0, "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16", "referenceNumber": "PORTAL-PAY"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "PENDING");

    // Partial debt payment on the remaining balance.
    app.post("/api/portal/debt/pay-partial")
        .token(fixture.token.clone())
        .json(json!({ "paymentMethodId": fixture.payment_method, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post("/api/portal/debt/pay-partial")
        .token(fixture.token.clone())
        .json(json!({
            "amount": 500.0, "paymentMethodId": fixture.payment_method, "paymentDate": "2026-12-16"
        }))
        .await
        .assert_bad_request();
    let partial = app
        .post("/api/portal/debt/pay-partial")
        .token(fixture.token.clone())
        .json(json!({
            "amount": 20.0, "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16", "referenceNumber": "PARTIAL"
        }))
        .await;
    partial.assert_created();
    assert_eq!(partial.json().as_array().unwrap().len(), 1);

    // Pay all remaining debt.
    let pay_all = app
        .post("/api/portal/debt/pay")
        .token(fixture.token.clone())
        .json(json!({
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "ALL"
        }))
        .await;
    pay_all.assert_created();
    assert_eq!(pay_all.json().as_array().unwrap().len(), 1);

    app.post("/api/portal/debt/pay")
        .token(fixture.token.clone())
        .json(json!({ "paymentMethodId": fixture.payment_method, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();

    let warehouse = create_warehouse(&app, "PayInvoiceOther").await;
    let (_other, other_rif) = create_customer(&app, "PayInvoiceOtherCustomer", true, &[warehouse]).await;
    let session = login_customer(&app, &other_rif).await;
    let other_token = session["accessToken"].as_str().unwrap().to_owned();
    app.post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(other_token)
        .json(json!({
            "amount": 10.0, "paymentMethodId": fixture.payment_method, "paymentDate": "2026-12-16"
        }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn pay_partial_across_multiple_invoices_creates_one_pending_payment_with_targets(app: Application) {
    let fixture = portal_fixture(&app, "PortalMultiPartial").await;
    let second_invoice = create_invoice(&app, fixture.customer, fixture.product, fixture.warehouse, 1.0, 100.0).await;

    let response = app
        .post("/api/portal/debt/pay-partial")
        .token(fixture.token.clone())
        .json(json!({
            "amount": 150.0,
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "PORTAL-PARTIAL-MULTI"
        }))
        .await;
    response.assert_created();
    let payments = response.json();
    let items = payments.as_array().expect("payment array");
    assert_eq!(items.len(), 1);
    let payment_id = items[0]["id"].as_str().expect("payment id").to_owned();
    assert_eq!(items[0]["amount"], 150.0);
    assert_eq!(items[0]["status"], "PENDING");

    let customer_id = fixture.customer;
    let payment_count: i64 =
        laravel::db::query!("SELECT COUNT(*) FROM payments WHERE customer_id = {customer_id} AND status = 'PENDING'")
            .scalar::<i64>()
            .await
            .expect("payment count")
            .unwrap_or(0);
    assert_eq!(payment_count, 1);

    let target_count: i64 = laravel::db::query!("SELECT COUNT(*) FROM payment_targets WHERE payment_id = {payment_id}")
        .scalar::<i64>()
        .await
        .expect("target count")
        .unwrap_or(0);
    assert_eq!(target_count, 2);

    app.assert_database_has(
        "payment_targets",
        json!({ "payment_id": payment_id, "invoice_id": fixture.invoice.to_string(), "amount": "100.00" }),
    )
    .await;
    app.assert_database_has(
        "payment_targets",
        json!({ "payment_id": payment_id, "invoice_id": second_invoice.to_string(), "amount": "50.00" }),
    )
    .await;
}

#[laravel::test]
async fn pay_all_with_customer_balance_creates_single_payment_with_breakdown_and_targets(app: Application) {
    let fixture = portal_fixture(&app, "PortalBalanceAll").await;
    let second_invoice = create_invoice(&app, fixture.customer, fixture.product, fixture.warehouse, 1.0, 100.0).await;
    app.post(&format!("/api/customers/{}/balance/advance", fixture.customer))
        .token(admin_token())
        .json(json!({ "amount": 60.0, "paymentMethodId": fixture.payment_method }))
        .await
        .assert_created();

    let response = app
        .post("/api/portal/debt/pay")
        .token(fixture.token.clone())
        .json(json!({
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-19",
            "referenceNumber": "PORTAL-ALL-BALANCE",
            "useBalance": true,
            "balanceAmount": 60.0
        }))
        .await;
    response.assert_created();
    let payments = response.json();
    let items = payments.as_array().expect("payment array");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["amount"], 200.0);
    assert_eq!(items[0]["balanceAmount"], 60.0);
    assert_eq!(items[0]["cashAmount"], 140.0);
    assert_eq!(items[0]["status"], "PENDING");
    let payment_id = items[0]["id"].as_str().expect("payment id").to_owned();

    let customer_id = fixture.customer;
    let pending_count: i64 =
        laravel::db::query!("SELECT COUNT(*) FROM payments WHERE customer_id = {customer_id} AND status = 'PENDING'")
            .scalar::<i64>()
            .await
            .expect("pending count")
            .unwrap_or(0);
    assert_eq!(pending_count, 1);

    let target_count: i64 = laravel::db::query!(
        "SELECT COUNT(*) FROM payment_targets pt
         JOIN payments p ON p.id = pt.payment_id
         WHERE p.customer_id = {customer_id}"
    )
    .scalar::<i64>()
    .await
    .expect("target count")
    .unwrap_or(0);
    assert_eq!(target_count, 2);
    app.assert_database_has(
        "payment_targets",
        json!({ "payment_id": payment_id, "invoice_id": fixture.invoice.to_string(), "amount": "100.00" }),
    )
    .await;
    app.assert_database_has(
        "payment_targets",
        json!({ "payment_id": payment_id, "invoice_id": second_invoice.to_string(), "amount": "100.00" }),
    )
    .await;
    assert_ne!(fixture.invoice, second_invoice);

    let balance_before: f64 =
        laravel::db::query!("SELECT total_balance::float8 FROM customer_balances WHERE customer_id = {customer_id}")
            .scalar::<f64>()
            .await
            .expect("balance before")
            .unwrap_or(0.0);
    assert_eq!(balance_before, 60.0);

    app.post(&format!("/api/payments/{payment_id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Pago validado" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED")
        .assert_json_path("amount", 200.0)
        .assert_json_path("balanceAmount", 60.0)
        .assert_json_path("cashAmount", 140.0);
    let balance_after: f64 =
        laravel::db::query!("SELECT total_balance::float8 FROM customer_balances WHERE customer_id = {customer_id}")
            .scalar::<f64>()
            .await
            .expect("balance after")
            .unwrap_or(0.0);
    assert_eq!(balance_after, 0.0);
    for invoice_id in [fixture.invoice, second_invoice] {
        app.assert_database_has("invoices", json!({ "id": invoice_id.to_string(), "status": "PAID" }))
            .await;
    }
}

#[laravel::test]
async fn pays_with_customer_balance_and_accepts_multipart_payment_uploads(app: Application) {
    let fixture = portal_fixture(&app, "BalancePay").await;
    app.post(&format!("/api/customers/{}/balance/advance", fixture.customer))
        .token(admin_token())
        .json(json!({ "amount": 60.0, "paymentMethodId": fixture.payment_method }))
        .await
        .assert_created();

    let summary = app
        .get("/api/portal/invoices/summary")
        .token(fixture.token.clone())
        .await;
    summary.assert_ok().assert_json_path("availableBalance", 60.0);

    let mixed = app
        .post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 100.0,
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "MIXED",
            "useBalance": true,
            "balanceAmount": 40.0
        }))
        .await;
    mixed
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 100.0)
        .assert_json_path("balanceAmount", 40.0)
        .assert_json_path("cashAmount", 60.0);

    let after_mixed = app
        .get("/api/portal/invoices/summary")
        .token(fixture.token.clone())
        .await;
    after_mixed.assert_ok().assert_json_path("availableBalance", 60.0);
    after_mixed.assert_ok().assert_json_path("pendingApprovalAmount", 100.0);

    let invoice = app
        .get(&format!("/api/portal/invoices/{}", fixture.invoice))
        .token(fixture.token.clone())
        .await;
    invoice.assert_ok().assert_json_path("status", "PENDING_PAYMENT");

    let _disk = laravel::storage::fake("uploads").expect("fake storage");
    let payload = json!({
        "amount": 10.0,
        "paymentMethodId": fixture.payment_method,
        "paymentDate": "2026-12-17",
        "referenceNumber": "MULTIPART"
    });
    let multipart = app
        .post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .attach(
            "request",
            laravel::http::client::Attachment::from_data(payload.to_string(), "request.json").mime("application/json"),
        )
        .attach(
            "justificante",
            laravel::http::client::Attachment::from_data(vec![1u8, 2, 3], "voucher.pdf").mime("application/pdf"),
        )
        .await;
    multipart.assert_created().assert_json_path("amount", 10.0);
    assert!(multipart.json()["voucherUrl"].as_str().is_some());
}

#[laravel::test]
async fn pays_invoice_entirely_with_customer_balance_without_payment_method(app: Application) {
    let fixture = portal_fixture(&app, "FullBalance").await;
    app.post(&format!("/api/customers/{}/balance/advance", fixture.customer))
        .token(admin_token())
        .json(json!({ "amount": 150.0, "paymentMethodId": fixture.payment_method }))
        .await
        .assert_created();

    let response = app
        .post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 100.0,
            "paymentDate": "2026-12-16",
            "useBalance": true,
            "balanceAmount": 100.0
        }))
        .await;
    response
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 100.0)
        .assert_json_path("balanceAmount", 100.0)
        .assert_json_path("cashAmount", 0.0);
    let payment_id = response.json()["id"].as_str().expect("payment id").to_owned();

    let invoice = app
        .get(&format!("/api/portal/invoices/{}", fixture.invoice))
        .token(fixture.token.clone())
        .await;
    invoice.assert_ok().assert_json_path("status", "PENDING_PAYMENT");
    let summary = app
        .get("/api/portal/invoices/summary")
        .token(fixture.token.clone())
        .await;
    summary.assert_ok().assert_json_path("availableBalance", 150.0);
    summary.assert_ok().assert_json_path("pendingApprovalAmount", 100.0);

    app.post(&format!("/api/payments/{payment_id}/approve"))
        .token(admin_token())
        .json(json!({ "reason": "Saldo validado" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED");

    let invoice = app
        .get(&format!("/api/portal/invoices/{}", fixture.invoice))
        .token(fixture.token.clone())
        .await;
    invoice.assert_ok().assert_json_path("status", "PAID");
    let summary = app
        .get("/api/portal/invoices/summary")
        .token(fixture.token.clone())
        .await;
    summary.assert_ok().assert_json_path("availableBalance", 50.0);
    summary.assert_ok().assert_json_path("pendingApprovalAmount", 0.0);
}

#[laravel::test]
async fn pays_invoice_with_multiple_payment_splits_and_validates_each_split(app: Application) {
    let fixture = portal_fixture(&app, "SplitPay").await;
    app.post(&format!("/api/customers/{}/balance/advance", fixture.customer))
        .token(admin_token())
        .json(json!({ "amount": 30.0, "paymentMethodId": fixture.payment_method }))
        .await
        .assert_created();

    app.post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 100.0,
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": null, "amount": 30.0 },
                { "paymentMethodId": fixture.payment_method, "amount": 40.0 },
                { "paymentMethodId": fixture.payment_method, "amount": 30.0 }
            ]
        }))
        .await
        .assert_bad_request();

    app.post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 100.0,
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": null, "amount": 30.0 },
                { "paymentMethodId": fixture.payment_method, "amount": 60.0, "referenceNumber": "REF-A" },
                { "paymentMethodId": fixture.payment_method, "amount": 5.0, "referenceNumber": "REF-B" }
            ]
        }))
        .await
        .assert_bad_request();

    let _disk = laravel::storage::fake("uploads").expect("fake storage");
    let payload = json!({
        "amount": 100.0,
        "paymentDate": "2026-12-21",
        "paymentSplits": [
            { "paymentMethodId": null, "amount": 30.0 },
            { "paymentMethodId": fixture.payment_method, "amount": 40.0, "referenceNumber": "REF-A" },
            { "paymentMethodId": fixture.payment_method, "amount": 30.0, "voucherIndex": 0 }
        ]
    });
    let response = app
        .post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .attach(
            "request",
            laravel::http::client::Attachment::from_data(payload.to_string(), "request.json")
                .mime("application/json"),
        )
        .attach(
            "justificantes[]",
            laravel::http::client::Attachment::from_data(vec![1u8, 2, 3], "voucher.pdf")
                .mime("application/pdf"),
        )
        .await;
    response
        .assert_created()
        .assert_json_path("amount", 100.0)
        .assert_json_path("balanceAmount", 30.0)
        .assert_json_path("cashAmount", 70.0)
        .assert_json_path("paymentSplits.0.source", "CUSTOMER_BALANCE")
        .assert_json_path("paymentSplits.0.amount", 30.0)
        .assert_json_path("paymentSplits.1.referenceNumber", "REF-A")
        .assert_json_path("paymentSplits.2.amount", 30.0);
    assert!(
        response.json()["paymentSplits"][2]["voucherUrl"]
            .as_str()
            .is_some()
    );

    app.post(&format!("/api/portal/invoices/{}/pay", fixture.invoice))
        .token(fixture.token.clone())
        .json(json!({
            "amount": 100.0,
            "paymentDate": "2026-12-21",
            "paymentSplits": [
                { "paymentMethodId": null, "amount": 31.0 },
                { "paymentMethodId": fixture.payment_method, "amount": 69.0, "referenceNumber": "REF-C" }
            ]
        }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn registers_advance_payment_and_approval_creates_customer_balance(app: Application) {
    let fixture = portal_fixture(&app, "AdvancePay").await;
    app.post("/api/portal/payments/advance")
        .token(fixture.token.clone())
        .json(json!({
            "amount": 25.0,
            "paymentMethodId": fixture.payment_method,
            "paymentDate": "2026-12-22",
            "referenceNumber": "ADV-1"
        }))
        .await
        .assert_created()
        .assert_json_path("status", "PENDING")
        .assert_json_path("amount", 25.0)
        .assert_json_path("paymentSplits.0.referenceNumber", "ADV-1");
    let customer_id = fixture.customer;
    let payment_id: Option<uuid::Uuid> = laravel::db::query!(
        "SELECT id FROM payments WHERE customer_id = {customer_id} AND amount = 25.00 AND status = 'PENDING'"
    )
    .scalar::<uuid::Uuid>()
    .await
    .expect("payment id");
    app.post(&format!("/api/payments/{}/approve", payment_id.expect("payment")))
        .token(admin_token())
        .json(json!({ "reason": "Anticipo validado" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED");
    app.get(&format!("/api/customers/{customer_id}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalBalance", 25.0);
}
