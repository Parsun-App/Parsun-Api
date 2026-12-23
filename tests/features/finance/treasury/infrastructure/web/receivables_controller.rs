use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::treasury::infrastructure::web::{
    add_stock, create_customer, create_invoice, create_payment, create_payment_method, create_product, create_warehouse,
};

#[laravel::test]
async fn requires_authentication_for_receivables_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/receivables/summary").await.assert_unauthorized();
    app.get("/api/receivables/customers").await.assert_unauthorized();
    app.get(&format!("/api/receivables/customers/{id}"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/receivables/customers/{id}/invoices"))
        .await
        .assert_unauthorized();
    app.get("/api/receivables/payments/pending").await.assert_unauthorized();
    app.get("/api/receivables/payments/history").await.assert_unauthorized();
    app.get(&format!("/api/receivables/customers/{id}/payment-history"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn returns_receivables_summary_lists_and_validates_action(app: Application) {
    app.get("/api/receivables/summary")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalCustomersWithDebt", 0)
        .assert_json_path("totalInvoicesWithDebt", 0);

    app.get("/api/receivables/customers?search=NoSuchCustomer")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get("/api/receivables/customers?action=NOPE")
        .token(operator_token())
        .await
        .assert_bad_request();

    let missing = Uuid::new_v4();
    app.get(&format!("/api/receivables/customers/{missing}"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("customerId", missing.to_string())
        .assert_json_path("totalDebt", 0.0);

    app.get(&format!("/api/receivables/customers/{missing}/invoices"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get(&format!("/api/receivables/customers/{missing}/payment-history"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get("/api/receivables/payments/history")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get("/api/receivables/customers/not-a-uuid")
        .token(operator_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn lists_customer_debt_invoices_and_payment_history(app: Application) {
    let warehouse = create_warehouse(&app, "Rec").await;
    let product = create_product(&app, "RecProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&app, "ReceivableCustomer", false, warehouse).await;
    let alias: Option<String> = db::query!("SELECT alias FROM customers WHERE id = {customer}")
        .scalar::<String>()
        .await
        .expect("alias");
    let alias = alias.expect("alias");
    let alias_token = alias.split_whitespace().last().expect("alias token").to_owned();
    let invoice = create_invoice(&app, customer, product, warehouse, 2.0, 50.0).await;
    let method = create_payment_method(&app, &unique_name("RecPM")).await;
    create_payment(&app, customer, invoice, Some(method), 30.0, "PENDING").await;

    let summary = app.get("/api/receivables/summary").token(admin_token()).await;
    summary.assert_ok();
    assert!(summary.json()["totalDebt"].as_f64().unwrap() >= 100.0);
    assert!(summary.json().get("totalPendingValidationAmount").is_none());
    assert!(summary.json().get("overdueInvoicesCount").is_none());

    let by_alias = app
        .get(&format!("/api/receivables/customers?search={alias_token}"))
        .token(operator_token())
        .await;
    by_alias
        .assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.customerId", customer.to_string());

    let customer_summary = app
        .get(&format!("/api/receivables/customers/{customer}"))
        .token(operator_token())
        .await;
    customer_summary
        .assert_ok()
        .assert_json_path("customerId", customer.to_string())
        .assert_json_path("pendingPaymentsAmount", 30.0)
        .assert_json_path("pendingPaymentsCount", 1);

    let invoices = app
        .get(&format!("/api/receivables/customers/{customer}/invoices"))
        .token(operator_token())
        .await;
    invoices.assert_ok();
    assert_eq!(invoices.json()["totalElements"], 1);
    assert_eq!(invoices.json()["content"][0]["invoiceId"], invoice.to_string());
    assert_eq!(invoices.json()["content"][0]["balance"], 100.0);
    assert_eq!(invoices.json()["content"][0]["realBalance"], 70.0);
    assert_eq!(
        invoices.json()["content"][0]["displayStatus"],
        "PARTIAL_PENDING_APPROVAL"
    );
    assert_eq!(invoices.json()["content"][0]["pendingPayment"]["amount"], 30.0);
    assert_eq!(
        invoices.json()["content"][0]["pendingPayment"]["status"],
        "PENDING"
    );
    assert_eq!(invoices.json()["content"][0]["lineCount"], 1);
    assert!(invoices.json()["content"][0]["merchantId"].is_string());
    assert!(invoices.json()["content"][0]["hasDeliveryFile"].is_null());

    let history = app
        .get(&format!("/api/receivables/customers/{customer}/payment-history"))
        .token(operator_token())
        .await;
    history.assert_ok();
    assert_eq!(history.json()["totalElements"], 1);

    let filtered_history = app
        .get(&format!(
            "/api/receivables/payments/history?type=PAYMENT&customerIds={customer}"
        ))
        .token(operator_token())
        .await;
    filtered_history.assert_ok();
    assert_eq!(filtered_history.json()["totalElements"], 1);

    let advance_history = app
        .get(&format!(
            "/api/receivables/payments/history?type=ADVANCE&customerIds={customer}"
        ))
        .token(operator_token())
        .await;
    advance_history.assert_ok();
    assert_eq!(advance_history.json()["totalElements"], 0);
}
