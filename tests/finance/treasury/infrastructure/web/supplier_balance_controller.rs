use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};
use crate::treasury::infrastructure::web::create_supplier;
use uuid::Uuid;

#[laravel::test]
async fn requires_authentication_for_supplier_balance_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/suppliers/{id}/balance"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/suppliers/{id}/balance/transactions"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/suppliers/{id}/balance/advance"))
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/suppliers/{id}/balance/refund"))
        .json(json!({}))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn reads_empty_balance_and_transactions(app: Application) {
    let supplier = create_supplier(&app, "BalanceRead").await;

    app.get(&format!("/api/suppliers/{supplier}/balance"))
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_path("supplierId", supplier.to_string())
        .assert_json_path("totalBalance", 0.0);

    app.get(&format!(
        "/api/suppliers/{supplier}/balance/transactions?page=0&size=10"
    ))
    .token(operator_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 0)
    .assert_json_count_at("content", 0);

    app.get("/api/suppliers/not-a-uuid/balance")
        .token(operator_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn registers_advance_refund_and_validates_amounts(app: Application) {
    let supplier = create_supplier(&app, "BalanceFlow").await;

    app.post(&format!("/api/suppliers/{supplier}/balance/advance"))
        .token(operator_token())
        .json(json!({ "amount": 0.0 }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/suppliers/{supplier}/balance/advance"))
        .token(operator_token())
        .json(json!({ "amount": 100.0, "notes": "Advance" }))
        .await
        .assert_created()
        .assert_json_path("totalBalance", 100.0);

    app.post(&format!("/api/suppliers/{supplier}/balance/refund"))
        .token(operator_token())
        .json(json!({ "amount": 150.0 }))
        .await
        .assert_bad_request();
    app.post(&format!("/api/suppliers/{supplier}/balance/refund"))
        .token(operator_token())
        .json(json!({ "amount": 40.0, "notes": "Refund" }))
        .await
        .assert_created()
        .assert_json_path("totalBalance", 60.0);

    app.get(&format!("/api/suppliers/{supplier}/balance/transactions"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 2)
        .assert_json_count_at("content", 2);
}
