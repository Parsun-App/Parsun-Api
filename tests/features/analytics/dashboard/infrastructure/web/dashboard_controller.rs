use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_for_dashboard_endpoints(app: Application) {
    for path in [
        "/api/dashboard/summary",
        "/api/dashboard/monthly-sales",
        "/api/dashboard/profit-summary",
        "/api/dashboard/top-products",
        "/api/dashboard/top-customers",
        "/api/dashboard/recent-activity",
        "/api/dashboard/invoice-due-schedule",
        "/api/dashboard/purchase-due-schedule",
    ] {
        app.get(path).await.assert_unauthorized();
    }
}

#[laravel::test]
async fn operator_without_permission_is_forbidden(app: Application) {
    for path in [
        "/api/dashboard/summary",
        "/api/dashboard/monthly-sales",
        "/api/dashboard/profit-summary",
        "/api/dashboard/top-products",
        "/api/dashboard/top-customers",
        "/api/dashboard/recent-activity",
        "/api/dashboard/invoice-due-schedule",
        "/api/dashboard/purchase-due-schedule",
    ] {
        app.get(path).token(operator_token()).await.assert_forbidden();
    }
}

#[laravel::test]
async fn admin_reads_dashboard_summary_and_report_endpoints(app: Application) {
    let summary = app.get("/api/dashboard/summary").token(admin_token()).await;
    summary.assert_ok();
    let body = summary.json();
    assert!(body["monthlySales"].is_number());
    assert!(body["monthlyCollected"].is_number());
    assert!(body["monthlyExpenses"].is_number());
    assert!(body["monthlyProfit"].is_number());
    assert!(body["overdueReceivables"].is_number());
    assert!(body.get("pendingOrders").is_none());
    assert!(body.get("pendingInvoices").is_none());
    assert!(body.get("overdueInvoices").is_none());
    assert!(body.get("lowStockProducts").is_none());

    let monthly = app
        .get("/api/dashboard/monthly-sales?period=MONTH")
        .token(admin_token())
        .await;
    monthly.assert_ok();
    assert_eq!(monthly.json().as_array().unwrap().len(), 12);

    for period in ["day", "week", "year", "INVALID"] {
        app.get(&format!("/api/dashboard/monthly-sales?period={period}"))
            .token(admin_token())
            .await
            .assert_ok();
        app.get(&format!("/api/dashboard/profit-summary?period={period}"))
            .token(admin_token())
            .await
            .assert_ok();
    }

    let profit = app.get("/api/dashboard/profit-summary").token(admin_token()).await;
    profit.assert_ok();
    assert!(profit.json()["billing"].is_number());
    assert!(profit.json()["expenses"].is_number());
    assert!(profit.json()["net"].is_number());

    for path in [
        "/api/dashboard/top-products?limit=5",
        "/api/dashboard/top-customers?limit=5",
        "/api/dashboard/recent-activity",
        "/api/dashboard/invoice-due-schedule?scope=ALL",
        "/api/dashboard/invoice-due-schedule?scope=OVERDUE",
        "/api/dashboard/invoice-due-schedule?scope=UPCOMING",
        "/api/dashboard/purchase-due-schedule?scope=ALL",
        "/api/dashboard/purchase-due-schedule?scope=OVERDUE",
        "/api/dashboard/purchase-due-schedule?scope=UPCOMING",
    ] {
        let response = app.get(path).token(admin_token()).await;
        response.assert_ok();
        assert!(response.json().is_array(), "expected array for {path}");
    }
}
