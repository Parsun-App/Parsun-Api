use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn operator_reaches_only_seeded_module_endpoints(app: Application) {
    app.get("/api/quotes").token(operator_token()).await.assert_ok();
    app.get("/api/orders").token(operator_token()).await.assert_ok();
    app.get("/api/customers").token(operator_token()).await.assert_ok();
    app.get("/api/payment-methods")
        .token(operator_token())
        .await
        .assert_ok();
    app.get("/api/receivables/summary")
        .token(operator_token())
        .await
        .assert_ok();
    app.get("/api/payables/summary")
        .token(operator_token())
        .await
        .assert_ok();
    app.get("/api/auth/profile").token(operator_token()).await.assert_ok();
    app.get("/api/notifications").token(operator_token()).await.assert_ok();
}

#[laravel::test]
async fn operator_is_rejected_from_ungranted_modules_and_nested_resources(app: Application) {
    let id = Uuid::new_v4();
    for path in [
        "/api/invoices".to_owned(),
        "/api/purchases".to_owned(),
        "/api/products".to_owned(),
        "/api/warehouses".to_owned(),
        "/api/suppliers".to_owned(),
        "/api/audit-events".to_owned(),
        "/api/users".to_owned(),
        format!("/api/invoices/{id}/credit-notes"),
        format!("/api/invoices/{id}/debit-notes"),
        format!("/api/invoices/{id}/returns"),
        format!("/api/purchases/{id}/returns"),
    ] {
        app.get(&path).token(operator_token()).await.assert_forbidden();
    }

    app.post("/api/invoices")
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(&format!("/api/invoices/{id}/credit-notes"))
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(&format!("/api/invoices/{id}/debit-notes"))
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(&format!("/api/invoices/{id}/returns"))
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post(&format!("/api/purchases/{id}/returns"))
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn administrator_reaches_every_business_module(app: Application) {
    for path in [
        "/api/invoices",
        "/api/purchases",
        "/api/products",
        "/api/warehouses",
        "/api/suppliers",
        "/api/audit-events?module=SALES",
        "/api/users",
        "/api/quotes",
        "/api/orders",
        "/api/customers",
        "/api/payment-methods",
    ] {
        app.get(path).token(admin_token()).await.assert_ok();
    }
}

#[laravel::test]
async fn protected_routes_require_authentication_before_permission_checks(app: Application) {
    app.get("/api/invoices").await.assert_unauthorized();
    app.get("/api/quotes").await.assert_unauthorized();
    app.get("/api/customers").await.assert_unauthorized();
}
