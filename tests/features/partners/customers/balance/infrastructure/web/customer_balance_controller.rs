use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_token;

async fn insert_customer(name: &str) -> Uuid {
    let id = Uuid::new_v4();
    let code: i64 = db::query!("SELECT COALESCE(MAX(code), 0) + 1 FROM customers")
        .scalar::<i64>()
        .await
        .expect("code")
        .unwrap_or(1);
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    let rif = format!("J-{n:08}-{}", n % 10);
    let legal_name = name.to_owned();
    db::query!(
        "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, credit_limit, notes, active, portal_access, created_at, updated_at) \
         VALUES ({id}, {code}, {legal_name}, 'BUSINESS', {rif}, 'Alias', 0, 0, 'Test', true, false, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("customer");
    id
}

#[laravel::test]
async fn requires_authentication_for_balance_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/customers/{id}/balance"))
        .await
        .assert_unauthorized();
    app.get(&format!("/api/customers/{id}/balance/transactions"))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/customers/{id}/balance/advance"))
        .json(json!({ "amount": 10, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/customers/{id}/balance/refund"))
        .json(json!({ "amount": 10, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_unauthorized();
    app.post(&format!("/api/customers/{id}/balance/add"))
        .json(json!({ "amount": 10, "notes": "Test" }))
        .await
        .assert_unauthorized();
    app.get("/api/reports/customers/balance-movements/pdf")
        .await
        .assert_unauthorized();
    app.get("/api/reports/customers/balance-movements/excel")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn returns_empty_balance_for_customer_without_movements(app: Application) {
    let customer_id = Uuid::new_v4();
    app.get(&format!("/api/customers/{customer_id}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "customerId": customer_id.to_string(), "totalBalance": 0 }));

    app.get(&format!("/api/customers/{customer_id}/balance/transactions"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("totalElements", 0)
        .assert_json_count_at("content", 0);
}

#[laravel::test]
async fn creates_advance_and_refund_and_persists_movements(app: Application) {
    let customer_id = insert_customer("Balance Corp").await;

    app.post(&format!("/api/customers/{customer_id}/balance/advance"))
        .token(admin_token())
        .json(json!({ "amount": 100, "paymentMethodId": Uuid::new_v4(), "notes": "Initial advance" }))
        .await
        .assert_created()
        .assert_json(json!({ "customerId": customer_id.to_string() }));
    app.assert_database_has(
        "customer_balances",
        json!({ "customer_id": customer_id.to_string(), "total_balance": 100 }),
    )
    .await;
    app.assert_database_has(
        "balance_transactions",
        json!({ "customer_id": customer_id.to_string(), "type": "ADVANCED", "amount": 100 }),
    )
    .await;

    app.post(&format!("/api/customers/{customer_id}/balance/refund"))
        .token(admin_token())
        .json(json!({ "amount": 40, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_created()
        .assert_json(json!({ "customerId": customer_id.to_string() }));
    app.assert_database_has(
        "customer_balances",
        json!({ "customer_id": customer_id.to_string(), "total_balance": 60 }),
    )
    .await;
    app.assert_database_has(
        "balance_transactions",
        json!({ "customer_id": customer_id.to_string(), "type": "REFUND", "amount": -40 }),
    )
    .await;

    app.get(&format!("/api/customers/{customer_id}/balance"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({ "customerId": customer_id.to_string() }))
        .assert_json_path("totalBalance", 60.0);

    app.get(&format!(
        "/api/customers/{customer_id}/balance/transactions?page=0&size=1"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 2)
    .assert_json_count_at("content", 1);
}

#[laravel::test]
async fn rejects_invalid_balance_operations(app: Application) {
    let customer_id = insert_customer("Validation Corp").await;

    for body in [
        json!({ "paymentMethodId": Uuid::new_v4() }),
        json!({ "amount": 0, "paymentMethodId": Uuid::new_v4() }),
        json!({ "amount": -5, "paymentMethodId": Uuid::new_v4() }),
        json!({ "amount": 10 }),
    ] {
        app.post(&format!("/api/customers/{customer_id}/balance/advance"))
            .token(admin_token())
            .json(body)
            .await
            .assert_bad_request();
    }

    app.post(&format!("/api/customers/{customer_id}/balance/refund"))
        .token(admin_token())
        .json(json!({ "amount": 10, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_status(409);

    app.post(&format!("/api/customers/{}/balance/refund", Uuid::new_v4()))
        .token(admin_token())
        .json(json!({ "amount": 10, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_status(409);

    app.get("/api/customers/not-a-uuid/balance")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/customers/{customer_id}/balance/transactions?size=0"))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get(&format!("/api/customers/{customer_id}/balance/transactions?page=-1"))
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn refund_above_balance_is_rejected(app: Application) {
    let customer_id = insert_customer("Refund Corp").await;
    app.post(&format!("/api/customers/{customer_id}/balance/advance"))
        .token(admin_token())
        .json(json!({ "amount": 20, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_created();
    app.post(&format!("/api/customers/{customer_id}/balance/refund"))
        .token(admin_token())
        .json(json!({ "amount": 50, "paymentMethodId": Uuid::new_v4() }))
        .await
        .assert_bad_request();
    app.assert_database_has(
        "customer_balances",
        json!({ "customer_id": customer_id.to_string(), "total_balance": 20 }),
    )
    .await;
}

#[laravel::test]
async fn creates_manual_balance_with_required_notes_and_filters_by_type(app: Application) {
    let customer_id = insert_customer("Manual Balance Corp").await;

    for body in [
        json!({ "amount": 10 }),
        json!({ "amount": 10, "notes": "   " }),
        json!({ "notes": "Missing amount" }),
        json!({ "amount": 0, "notes": "Zero amount" }),
        json!({ "amount": 10, "notes": "x".repeat(101) }),
        json!({ "amount": 10, "notes": "Valid note", "reference": "r".repeat(101) }),
    ] {
        app.post(&format!("/api/customers/{customer_id}/balance/add"))
            .token(admin_token())
            .json(body)
            .await
            .assert_bad_request();
    }

    app.post(&format!("/api/customers/{customer_id}/balance/add"))
        .token(admin_token())
        .json(json!({ "amount": 25, "notes": "Ajuste manual", "reference": "REF-MANUAL-1" }))
        .await
        .assert_created()
        .assert_json_path("totalBalance", 25.0);
    app.assert_database_has(
        "balance_transactions",
        json!({
            "customer_id": customer_id.to_string(),
            "type": "MANUAL",
            "amount": 25,
            "number": "Ajuste manual",
            "reference_number": "REF-MANUAL-1"
        }),
    )
    .await;

    app.get(&format!(
        "/api/customers/{customer_id}/balance/transactions?page=0&size=10&type=MANUAL"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 1)
    .assert_json_path("content.0.type", "MANUAL");

    app.get(&format!(
        "/api/customers/{customer_id}/balance/transactions?page=0&size=10&type=USES"
    ))
    .token(admin_token())
    .await
    .assert_ok()
    .assert_json_path("totalElements", 0);
}

#[laravel::test]
async fn generates_balance_movement_reports_in_pdf_and_excel(app: Application) {
    let customer_id = insert_customer("Report Balance Corp").await;
    app.post(&format!("/api/customers/{customer_id}/balance/add"))
        .token(admin_token())
        .json(json!({ "amount": 30, "notes": "Reporte manual", "reference": "REF-REPORT" }))
        .await
        .assert_created();

    app.get(&format!(
        "/api/reports/customers/balance-movements/pdf?customerId={customer_id}&type=MANUAL"
    ))
    .token(admin_token())
    .await
    .assert_ok();
    app.get(&format!(
        "/api/reports/customers/balance-movements/excel?customerId={customer_id}&number=Reporte&reference=Reporte&amount=30"
    ))
    .token(admin_token())
    .await
    .assert_ok();
    app.get(&format!(
        "/api/reports/customers/balance-movements/pdf?customerId={customer_id}&type=INVALID"
    ))
    .token(admin_token())
    .await
    .assert_bad_request();
}
