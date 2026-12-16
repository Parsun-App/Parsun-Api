use laravel::testing::prelude::*;

use crate::infrastructure::web::portal_fixture;
use crate::support::auth::admin_token;

#[laravel::test]
async fn dashboard_requires_portal_customer(app: Application) {
    app.get("/api/portal/dashboard").await.assert_unauthorized();
    app.get("/api/portal/dashboard")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn returns_dashboard_for_customer_invoices(app: Application) {
    let fixture = portal_fixture(&app, "Dash").await;
    let response = app.get("/api/portal/dashboard").token(fixture.token).await;
    response
        .assert_ok()
        .assert_json_path("pendingInvoices", 1)
        .assert_json_path("pendingAmount", 100.0);
}
