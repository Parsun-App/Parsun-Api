use laravel::auth::Authenticated;
use laravel::http::IntoResponse;
use laravel::prelude::Query;
use laravel::testing::prelude::*;

use app::features::finance::treasury::reporting::application::dto::query::cash_closing_query::CashClosingQuery;
use app::features::finance::treasury::reporting::infrastructure::persistence::adapters::cash_closing_query_adapter::CashClosingQueryAdapter;
use app::features::finance::treasury::reporting::infrastructure::web::cash_closing_controller;
use app::shared::infrastructure::security::JwtUser;

use crate::support::auth::{admin_id, admin_token, operator_token};

use crate::support::fixtures::unique_name;
use crate::support::pdf::pdf_text;
use crate::treasury::infrastructure::web::{
    add_stock, create_customer, create_invoice, create_payment_method, create_product, create_warehouse,
};

const PDF_CONTENT_TYPE: &str = "application/pdf";
const XLSX_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

fn admin_jwt() -> JwtUser {
    JwtUser {
        id: admin_id(),
        email: "gabriel@gmail.com".into(),
        role: "SUPER_ADMIN".into(),
    }
}

async fn download_bytes(download: laravel::http::Download) -> Vec<u8> {
    let response = download.into_response().into_http();
    laravel::axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body")
        .to_vec()
}

#[laravel::test]
async fn requires_authentication_for_cash_closing_reports(app: Application) {
    for path in [
        "/api/reports/finance/cash-closing/detail/pdf",
        "/api/reports/finance/cash-closing/detail/excel",
        "/api/reports/finance/cash-closing/summary/pdf",
        "/api/reports/finance/cash-closing/summary/excel",
    ] {
        app.get(path).await.assert_unauthorized();
    }
}

#[laravel::test]
async fn forbids_cash_closing_reports_without_its_permission(app: Application) {
    app.get("/api/reports/finance/cash-closing/detail/pdf")
        .token(operator_token())
        .await
        .assert_forbidden();
    app.get("/api/reports/finance/cash-closing/summary/excel")
        .token(operator_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn generates_cash_closing_detail_and_summary_reports(app: Application) {
    let warehouse = create_warehouse(&app, "CashClose").await;
    let product = create_product(&app, "CashCloseProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&app, "CashCloseCustomer", false, warehouse).await;
    let invoice = create_invoice(&app, customer, product, warehouse, 1.0, 80.0).await;
    let method = create_payment_method(&app, &unique_name("CashCloseMethod")).await;
    let today = laravel::time::today().to_string();
    app.post(&format!("/api/payments/invoices/{invoice}/pay"))
        .token(operator_token())
        .json(json!({
            "paymentMethodId": method,
            "paymentDate": today,
            "amount": 30.0,
            "referenceNumber": unique_name("CashClosePay")
        }))
        .await
        .assert_created();
    app.post(&format!("/api/invoices/{invoice}/credit-notes"))
        .token(admin_token())
        .json(json!({ "amount": 10.0, "reason": "Cash closing fixture" }))
        .await
        .assert_created();

    for path in [
        "/api/reports/finance/cash-closing/detail/pdf",
        "/api/reports/finance/cash-closing/summary/pdf",
    ] {
        let response = app.get(path).token(admin_token()).await;
        response
            .assert_ok()
            .assert_header_contains("content-type", PDF_CONTENT_TYPE);
        assert!(response.text().starts_with("%PDF-"));
    }

    for path in [
        "/api/reports/finance/cash-closing/detail/excel",
        "/api/reports/finance/cash-closing/summary/excel",
    ] {
        let response = app.get(path).token(admin_token()).await;
        response
            .assert_ok()
            .assert_header_contains("content-type", XLSX_CONTENT_TYPE);
        assert!(response.text().starts_with("PK"));
    }

    let detail =
        cash_closing_controller::detail_pdf(Authenticated(admin_jwt()), Query(CashClosingQuery { date: None }))
            .await
            .expect("detail pdf");
    let detail_text = pdf_text(&download_bytes(detail).await);
    assert!(detail_text.contains("CIERRE DE CAJA DETALLADO"));
    assert!(detail_text.contains("80,00"));

    let summary =
        cash_closing_controller::summary_pdf(Authenticated(admin_jwt()), Query(CashClosingQuery { date: None }))
            .await
            .expect("summary pdf");
    let summary_text = pdf_text(&download_bytes(summary).await);
    assert!(summary_text.contains("CIERRE DE CAJA RESUMEN"));
    assert!(summary_text.contains("80,00"));
    assert!(summary_text.contains("30,00"));
    assert!(summary_text.contains("70,00"));

    app.get("/api/reports/finance/cash-closing/detail/pdf?date=not-a-date")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.get("/api/reports/finance/cash-closing/summary/excel?date=2026-13-01")
        .token(admin_token())
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn splits_payment_between_method_and_balance_amount(app: Application) {
    let warehouse = create_warehouse(&app, "CashCloseSplit").await;
    let product = create_product(&app, "CashCloseSplitProduct").await;
    add_stock(&app, warehouse, product, 5.0).await;
    let (customer, _) = create_customer(&app, "CashCloseSplitCustomer", false, warehouse).await;
    let invoice = create_invoice(&app, customer, product, warehouse, 1.0, 100.0).await;
    let method = create_payment_method(&app, &unique_name("CashCloseSplitMethod")).await;
    let today = laravel::time::today().to_string();

    app.post(&format!("/api/customers/{customer}/balance/advance"))
        .token(admin_token())
        .json(json!({ "amount": 10.0, "paymentMethodId": method }))
        .await
        .assert_created();

    let payment = app
        .post("/api/payments")
        .token(admin_token())
        .json(json!({
            "customerId": customer,
            "status": "APPLIED",
            "amount": 40.0,
            "balanceAmount": 10.0,
            "paymentMethodId": method,
            "paymentDate": today,
            "referenceNumber": unique_name("CashCloseSplitPay"),
            "targetInvoiceId": invoice
        }))
        .await;
    payment.assert_created();
    let payment_number = payment.json()["paymentNumber"]
        .as_str()
        .expect("payment number")
        .to_owned();

    let report = CashClosingQueryAdapter::new().load(&today).await.expect("report");
    let row = report
        .receivables
        .rows
        .iter()
        .find(|row| row.document_number == payment_number)
        .expect("payment row");
    assert_eq!(row.total_operation, 40.0);
    assert_eq!(row.method_amounts.iter().sum::<f64>(), 30.0);
    assert_eq!(row.balance_applied, 10.0);
}
