use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::{
    create_customer, create_finance_payment, create_warehouse, login_customer, portal_fixture,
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
