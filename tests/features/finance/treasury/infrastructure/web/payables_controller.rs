use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::treasury::infrastructure::web::{
    add_stock, create_payment_method, create_product, create_purchase, create_supplier, create_warehouse,
};

#[laravel::test]
async fn requires_authentication_for_payables_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get("/api/payables/summary").await.assert_unauthorized();
    app.get("/api/payables/suppliers").await.assert_unauthorized();
    app.get(&format!("/api/payables/suppliers/{id}"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/payables/suppliers/{id}/purchases"))
        .await
        .assert_unauthorized();
    app.get("/api/payables/payments/history").await.assert_unauthorized();
    app.get(&format!("/api/payables/suppliers/{id}/payment-history"))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn returns_payables_summary_lists_and_not_found(app: Application) {
    app.get("/api/payables/summary")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalSuppliersWithDebt", 0)
        .assert_json_path("totalPurchasesWithDebt", 0);

    app.get("/api/payables/suppliers?search=NoSuchSupplier")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0)
        .assert_json_count_at("content", 0);

    app.get("/api/payables/suppliers")
        .token(operator_token())
        .await
        .assert_ok();

    app.get("/api/payables/suppliers?action=INVALID")
        .token(operator_token())
        .await
        .assert_bad_request();

    let missing = Uuid::new_v4();
    app.get(&format!("/api/payables/suppliers/{missing}"))
        .token(operator_token())
        .await
        .assert_bad_request();
    app.get("/api/payables/suppliers/not-a-uuid")
        .token(operator_token())
        .await
        .assert_bad_request();

    app.get(&format!("/api/payables/suppliers/{missing}/purchases"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get("/api/payables/payments/history")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);

    app.get(&format!("/api/payables/suppliers/{missing}/payment-history"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0);
}

#[laravel::test]
async fn lists_supplier_with_confirmed_purchase_debt(app: Application) {
    let supplier = create_supplier(&app, "PayableSupplier").await;
    let method = create_payment_method(&app, &unique_name("PayablePM")).await;
    let warehouse = create_warehouse(&app, "Payable").await;
    let product = create_product(&app, "PayableProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let purchase = create_purchase(&app, supplier, product, warehouse, 1.0, 50.0).await;
    app.put(&format!("/api/purchases/{purchase}/confirm"))
        .token(admin_token())
        .json(json!({}))
        .await
        .assert_ok();

    app.get(&format!("/api/payables/suppliers/{}", supplier))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("supplierId", supplier.to_string());

    let detail = app
        .get(&format!("/api/payables/suppliers/{supplier}"))
        .token(admin_token())
        .await;
    detail.assert_ok();
    assert!(detail.json()["totalDebt"].as_f64().unwrap() >= 50.0);

    let purchases = app
        .get(&format!("/api/payables/suppliers/{supplier}/purchases"))
        .token(operator_token())
        .await;
    purchases.assert_ok();
    assert!(purchases.json()["totalElements"].as_i64().unwrap() >= 1);

    app.post("/api/supplier-payments")
        .token(admin_token())
        .json(json!({
            "supplierId": supplier, "amount": 10.0, "paymentMethodId": method,
            "paymentDate": "2026-12-16", "referenceNumber": "PEND-1"
        }))
        .await
        .assert_created();

    let history = app
        .get(&format!("/api/payables/suppliers/{supplier}/payment-history"))
        .token(operator_token())
        .await;
    history.assert_ok();
    assert_eq!(history.json()["totalElements"], 1);
}

#[laravel::test]
async fn supplier_purchases_only_filter_debt_when_requested(app: Application) {
    let supplier = create_supplier(&app, "PayableFilterSupplier").await;
    let warehouse = create_warehouse(&app, "PayableFilter").await;
    let product = create_product(&app, "PayableFilterProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    create_purchase(&app, supplier, product, warehouse, 1.0, 50.0).await;

    app.get(&format!("/api/payables/suppliers/{supplier}/purchases"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 1);

    app.get(&format!(
        "/api/payables/suppliers/{supplier}/purchases?includeNonDebt=false"
    ))
    .token(operator_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 0);
}
