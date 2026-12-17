use app::features::partners::customers::credit::application::exceptions::credit_limit_exceeded_exception::CreditError;
use app::features::partners::customers::credit::application::ports::r#out::credit_validation_gateway::CreditValidationGateway;
use app::features::partners::customers::credit::infrastructure::integration::local_credit_validation_gateway::LocalCreditValidationGateway;
use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_id;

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

async fn insert_invoice(customer_id: Uuid, customer_name: &str, subtotal: i64, days_ago: i32) -> Uuid {
    let id = Uuid::new_v4();
    let number = format!("INV-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let created_by = admin_id();
    let created_by_name = "Admin".to_owned();
    let customer_name = customer_name.to_owned();
    let rif = "J-12345678-9".to_owned();
    let subtotal = laravel::numeric::Decimal::from(subtotal);
    db::query!(
        "INSERT INTO invoices (id, invoice_number, customer_id, customer_name, customer_rif, created_by, created_by_name, status, subtotal, issue_date, due_date) \
         VALUES ({id}, {number}, {customer_id}, {customer_name}, {rif}, {created_by}, {created_by_name}, 'PENDING_PAYMENT', {subtotal}, CURRENT_DATE - {days_ago}, CURRENT_DATE - {days_ago})"
    )
    .insert()
    .await
    .expect("invoice");
    id
}

#[laravel::test]
async fn returns_customer_not_found_for_unknown_customer(_app: Application) {
    let gateway = LocalCreditValidationGateway::new();
    let error = gateway.get_credit_status(Uuid::new_v4()).await.expect_err("missing");
    assert!(matches!(error, CreditError::CustomerNotFound(_)));
}

#[laravel::test]
async fn computes_credit_status_without_invoices(_app: Application) {
    let customer_id = insert_customer("Credit Corp", 150).await;
    let gateway = LocalCreditValidationGateway::new();
    let status = gateway.get_credit_status(customer_id).await.expect("status");
    assert_eq!(status.customer_id, customer_id);
    assert_eq!(status.customer_name, "Credit Corp");
    assert_eq!(status.credit_limit.as_f64(), Some(150.0));
    assert_eq!(status.pending_balance.as_f64(), Some(0.0));
    assert_eq!(status.available_credit.as_f64(), Some(150.0));
    assert!(status.overdue_invoices.is_empty());
    assert!(!status.has_overdue);
    assert!(status.can_create_credit_invoice);
}

#[laravel::test]
async fn computes_pending_and_overdue_invoices(_app: Application) {
    let customer_id = insert_customer("Overdue Corp", 100).await;
    let _invoice = insert_invoice(customer_id, "Overdue Corp", 150, 10).await;
    let gateway = LocalCreditValidationGateway::new();

    let status = gateway.get_credit_status(customer_id).await.expect("status");
    assert_eq!(status.pending_balance.as_f64(), Some(150.0));
    assert_eq!(status.available_credit.as_f64(), Some(0.0));
    assert!(status.has_overdue);
    assert!(!status.can_create_credit_invoice);
    assert_eq!(status.overdue_invoices.len(), 1);
    assert_eq!(status.overdue_invoices[0].amount.as_f64(), Some(150.0));
    assert_eq!(status.overdue_invoices[0].days_overdue, 10);

    let overdue = gateway.find_all_overdue_invoices().await.expect("overdue");
    assert_eq!(overdue.len(), 1);
    assert_eq!(overdue[0].invoice_number, status.overdue_invoices[0].invoice_number);
}
