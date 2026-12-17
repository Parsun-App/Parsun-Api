use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, operator_token};
use crate::support::fixtures::unique_name;
use crate::treasury::infrastructure::web::{
    add_stock, create_customer, create_invoice, create_payment, create_payment_method, create_product, create_warehouse,
};

#[laravel::test]
async fn requires_authentication_for_payment_reports(app: Application) {
    let id = Uuid::new_v4();
    app.get(&format!("/api/reports/finance/payments/{id}/pdf"))
        .await
        .assert_unauthorized();
    app.get("/api/reports/finance/payment-history/pdf")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn generates_payment_and_payment_history_pdfs(app: Application) {
    let warehouse = create_warehouse(&app, "PayRpt").await;
    let product = create_product(&app, "PayRptProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&app, "PayRptCustomer", false, warehouse).await;
    let invoice = create_invoice(&app, customer, product, warehouse, 1.0, 80.0).await;
    let method = create_payment_method(&app, &unique_name("PayRptPM")).await;
    let payment = create_payment(&app, customer, invoice, Some(method), 20.0, "PENDING").await;
    let payment_id = payment["id"].as_str().unwrap();

    let payment_pdf = app
        .get(&format!("/api/reports/finance/payments/{payment_id}/pdf"))
        .token(operator_token())
        .await;
    payment_pdf
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(payment_pdf.text().starts_with("%PDF-"));

    app.get(&format!("/api/reports/finance/payments/{}/pdf", Uuid::new_v4()))
        .token(operator_token())
        .await
        .assert_not_found();
    app.get("/api/reports/finance/payments/not-a-uuid/pdf")
        .token(operator_token())
        .await
        .assert_bad_request();

    let history = app
        .get(&format!(
            "/api/reports/finance/payment-history/pdf?customerId={customer}&dateFrom=2026-01-01&dateTo=2026-12-31"
        ))
        .token(admin_token())
        .await;
    history
        .assert_ok()
        .assert_header_contains("content-type", "application/pdf");
    assert!(history.text().starts_with("%PDF-"));
}
