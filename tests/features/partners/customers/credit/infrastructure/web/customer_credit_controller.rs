use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token};

async fn insert_customer(name: &str, limit: i64) -> Uuid {
    let id = Uuid::new_v4();
    let code: i64 = db::query!("SELECT COALESCE(MAX(code), 0) + 1 FROM customers")
        .scalar::<i64>()
        .await
        .expect("code")
        .unwrap_or(1);
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    let rif = format!("J-{n:08}-{}", n % 10);
    let legal_name = name.to_owned();
    let limit = laravel::numeric::Decimal::from(limit);
    db::query!(
        "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, credit_limit, notes, active, portal_access, created_at, updated_at) \
         VALUES ({id}, {code}, {legal_name}, 'BUSINESS', {rif}, 'Alias', 0, {limit}, 'Test', true, false, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("customer");
    id
}

async fn insert_invoice(customer_id: Uuid, customer_name: &str, subtotal: i64) -> String {
    let id = Uuid::new_v4();
    let number = format!("INV-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let created_by = admin_id();
    let created_by_name = "Admin".to_owned();
    let customer_name = customer_name.to_owned();
    let rif = "J-12345678-9".to_owned();
    let subtotal = laravel::numeric::Decimal::from(subtotal);
    db::query!(
        "INSERT INTO invoices (id, invoice_number, customer_id, customer_name, customer_rif, created_by, created_by_name, status, subtotal, issue_date, due_date) \
         VALUES ({id}, {number}, {customer_id}, {customer_name}, {rif}, {created_by}, {created_by_name}, 'PENDING_PAYMENT', {subtotal}, CURRENT_DATE - 5, CURRENT_DATE - 5)"
    )
    .insert()
    .await
    .expect("invoice");
    number
}

#[laravel::test]
async fn requires_authentication_for_credit_endpoints(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/customers/{id}/credit"))
        .await
        .assert_unauthorized();
    app.get("/api/customers/credit/overdue").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_credit_status_for_customer(app: Application) {
    let customer_id = insert_customer("Credit Corp", 200).await;
    app.get(&format!("/api/customers/{customer_id}/credit"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(json!({
            "customerId": customer_id.to_string(),
            "customerName": "Credit Corp",
            "creditLimit": 200.0,
            "pendingBalance": 0,
            "availableCredit": 200.0,
            "hasOverdue": false,
            "canCreateCreditInvoice": true
        }));
}

#[laravel::test]
async fn returns_credit_status_with_overdue_invoice(app: Application) {
    let customer_id = insert_customer("Overdue Corp", 100).await;
    let number = insert_invoice(customer_id, "Overdue Corp", 80).await;
    app.get(&format!("/api/customers/{customer_id}/credit"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("pendingBalance", 80.0)
        .assert_json_path("availableCredit", 20.0)
        .assert_json_path("hasOverdue", true)
        .assert_json_path("canCreateCreditInvoice", false)
        .assert_json_path("overdueInvoices.0.invoiceNumber", number.clone());

    app.get("/api/customers/credit/overdue")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("0.invoiceNumber", number)
        .assert_json_path("0.amount", 80.0);
}

#[laravel::test]
async fn ignores_cancelled_payment_allocations_in_credit_status(app: Application) {
    let customer_id = insert_customer("Cancelled Payment Corp", 200).await;
    let number = insert_invoice(customer_id, "Cancelled Payment Corp", 80).await;
    let invoice_id: Uuid = db::query!("SELECT id FROM invoices WHERE invoice_number = {number}")
        .scalar::<Uuid>()
        .await
        .expect("invoice id")
        .expect("invoice id");
    let payment_id = Uuid::new_v4();
    let payment_number = format!("PAY-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let amount = laravel::numeric::Decimal::from(80i64);
    db::query!(
        "INSERT INTO payments (id, payment_number, customer_id, amount, payment_date, status,
                               target_invoice_id, applied_amount)
         VALUES ({payment_id}, {payment_number}, {customer_id}, {amount}, CURRENT_DATE, 'CANCELLED',
                 {invoice_id}, {amount})"
    )
    .insert()
    .await
    .expect("payment");
    let allocation_id = Uuid::new_v4();
    db::query!(
        "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount)
         VALUES ({allocation_id}, {payment_id}, {invoice_id}, {amount})"
    )
    .insert()
    .await
    .expect("allocation");

    app.get(&format!("/api/customers/{customer_id}/credit"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("pendingBalance", 80.0)
        .assert_json_path("availableCredit", 120.0);
}

#[laravel::test]
async fn rejects_unknown_customer_and_invalid_uuid(app: Application) {
    app.get(&format!("/api/customers/{}/credit", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/customers/not-a-uuid/credit")
        .token(admin_token())
        .await
        .assert_bad_request();
}
