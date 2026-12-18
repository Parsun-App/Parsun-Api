use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::treasury::infrastructure::web::{
    add_stock, create_payment_method, create_product, create_purchase, create_supplier, create_warehouse,
};

#[laravel::test]
async fn requires_authentication_for_supplier_payment_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/supplier-payments").await.assert_unauthorized();
    app.post("/api/supplier-payments")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/supplier-payments/{id}/approve"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/supplier-payments/{id}/reject"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.delete(&format!("/api/supplier-payments/{id}"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/supplier-payments/purchases/{id}/pay"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/supplier-payments/suppliers/{id}/pay-all"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/supplier-payments/suppliers/{id}/pay-partial"))
        .json(json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn creates_lists_and_validates_supplier_payment(app: Application) {
    let supplier = create_supplier(&app, "SupplierPayment").await;
    let method = create_payment_method(&app, &unique_name("SPMethod")).await;

    app.post("/api/supplier-payments")
        .token(operator_token())
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post("/api/supplier-payments")
        .token(operator_token())
        .json(json!({ "supplierId": supplier, "amount": 0.0 }))
        .await
        .assert_bad_request();
    app.post("/api/supplier-payments")
        .token(operator_token())
        .json(json!({ "supplierId": supplier, "amount": 50.0, "status": "BOGUS" }))
        .await
        .assert_bad_request();

    let response = app
        .post("/api/supplier-payments")
        .token(operator_token())
        .json(json!({
            "supplierId": supplier,
            "status": "PENDING",
            "amount": 50.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16",
            "referenceNumber": "SUP-REF-1",
            "notes": "Pending supplier payment"
        }))
        .await;
    response.assert_created().assert_json_path("status", "PENDING");
    assert!(response.json()["id"].is_string());

    app.post("/api/supplier-payments")
        .token(operator_token())
        .json(json!({
            "supplierId": supplier,
            "status": "PENDING",
            "amount": 15.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16"
        }))
        .await
        .assert_bad_request();

    app.post("/api/supplier-payments")
        .token(operator_token())
        .json(json!({
            "supplierId": Uuid::new_v4(),
            "status": "PENDING",
            "amount": 10.0,
            "paymentMethodId": method,
            "paymentDate": "2026-12-16"
        }))
        .await
        .assert_bad_request();

    app.get(&format!("/api/supplier-payments?supplierId={supplier}&status=PENDING"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);
}

#[laravel::test]
async fn approves_rejects_and_deletes_supplier_payments(app: Application) {
    let supplier = create_supplier(&app, "SupplierDecision").await;
    let method = create_payment_method(&app, &unique_name("DecisionPM")).await;

    let first = app
        .post("/api/supplier-payments")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier, "amount": 25.0, "paymentMethodId": method,
            "paymentDate": "2026-12-16", "referenceNumber": "A"
        }))
        .await;
    first.assert_created();
    let first_id = first.json()["id"].as_str().unwrap().to_owned();
    app.post(&format!("/api/supplier-payments/{first_id}/approve"))
        .token(operator_token())
        .json(json!({ "reason": " " }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/supplier-payments/{first_id}/approve"))
        .token(operator_token())
        .json(json!({ "reason": "Approved by operator" }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED");
    app.post(&format!("/api/supplier-payments/{first_id}/approve"))
        .token(operator_token())
        .json(json!({ "reason": "Again" }))
        .await
        .assert_status(409);
    app.delete(&format!("/api/supplier-payments/{first_id}"))
        .token(admin_token())
        .await
        .assert_status(409);

    let second = app
        .post("/api/supplier-payments")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier, "amount": 30.0, "paymentMethodId": method,
            "paymentDate": "2026-12-16", "referenceNumber": "B"
        }))
        .await;
    second.assert_created();
    let second_id = second.json()["id"].as_str().unwrap().to_owned();
    app.post(&format!("/api/supplier-payments/{second_id}/reject"))
        .token(operator_token())
        .json(json!({ "reason": "Incorrect amount" }))
        .await
        .assert_ok()
        .assert_json_path("status", "REJECTED");
    app.delete(&format!("/api/supplier-payments/{second_id}"))
        .token(admin_token())
        .await
        .assert_no_content();

    app.delete(&format!("/api/supplier-payments/{}", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn pays_purchase_and_supplier_debt_with_validation(app: Application) {
    let supplier = create_supplier(&app, "SupplierPayFlow").await;
    let method = create_payment_method(&app, &unique_name("PayFlowPM")).await;
    let warehouse = create_warehouse(&app, "SupPay").await;
    let product = create_product(&app, "SupPayProduct").await;
    add_stock(&app, warehouse, product, 10.0).await;
    let purchase = create_purchase(&app, supplier, product, warehouse, 1.0, 50.0).await;
    let confirm = app
        .put(&format!("/api/purchases/{purchase}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await;
    confirm.assert_ok();

    app.post(&format!("/api/supplier-payments/purchases/{}/pay", Uuid::new_v4()))
        .token(operator_token())
        .json(json!({ "amount": 10.0, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/supplier-payments/purchases/{purchase}/pay"))
        .token(operator_token())
        .json(json!({ "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/supplier-payments/purchases/{purchase}/pay"))
        .token(operator_token())
        .json(json!({ "amount": 100.0, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/supplier-payments/purchases/{purchase}/pay"))
        .token(operator_token())
        .json(json!({
            "amount": 20.0, "paymentMethodId": method,
            "paymentDate": "2026-12-16", "referenceNumber": "PUR-PAY"
        }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED");

    app.post(&format!("/api/supplier-payments/suppliers/{}/pay-all", Uuid::new_v4()))
        .token(operator_token())
        .json(json!({ "amount": 10.0, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/supplier-payments/suppliers/{supplier}/pay-all"))
        .token(operator_token())
        .json(json!({ "amount": 0.0, "paymentDate": "2026-12-16" }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/supplier-payments/suppliers/{supplier}/pay-partial"))
        .token(operator_token())
        .json(json!({
            "amount": 10.0, "paymentMethodId": method,
            "paymentDate": "2026-12-16", "referenceNumber": "SUP-PARTIAL"
        }))
        .await
        .assert_ok()
        .assert_json_path("status", "APPLIED");
}
