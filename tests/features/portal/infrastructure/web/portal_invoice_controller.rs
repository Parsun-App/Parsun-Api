use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::infrastructure::web::{create_customer, create_warehouse, login_customer, portal_fixture};
use crate::support::auth::admin_token;

#[laravel::test]
async fn invoice_endpoints_require_portal_customer_token(app: Application) {
    app.get("/api/portal/invoices").await.assert_unauthorized();
    app.get("/api/portal/invoices/summary").await.assert_unauthorized();
    app.get(&format!("/api/portal/invoices/{}", Uuid::new_v4()))
        .await
        .assert_unauthorized();
    app.get("/api/portal/invoices")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn lists_invoices_and_summary_for_own_customer_only(app: Application) {
    let fixture = portal_fixture(&app, "Inv").await;
    let list = app.get("/api/portal/invoices").token(fixture.token.clone()).await;
    list.assert_ok()
        .assert_json_path("totalElements", 1)
        .assert_json_path("content.0.id", fixture.invoice.to_string());

    let summary = app
        .get("/api/portal/invoices/summary")
        .token(fixture.token.clone())
        .await;
    summary
        .assert_ok()
        .assert_json_path("pendingCount", 1)
        .assert_json_path("totalDebt", 100.0);

    let detail = app
        .get(&format!("/api/portal/invoices/{}", fixture.invoice))
        .token(fixture.token.clone())
        .await;
    detail
        .assert_ok()
        .assert_json_path("id", fixture.invoice.to_string())
        .assert_json_path("total", 100.0);

    app.get(&format!("/api/portal/invoices/{}", Uuid::new_v4()))
        .token(fixture.token.clone())
        .await
        .assert_not_found();
    app.get("/api/portal/invoices/not-a-uuid")
        .token(fixture.token)
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn forbids_accessing_another_customers_invoice(app: Application) {
    let warehouse = create_warehouse(&app, "OtherInv").await;
    let fixture = portal_fixture(&app, "Owner").await;
    let (_other_id, other_rif) = create_customer(&app, "OtherInvCustomer", true, &[warehouse]).await;
    let other_session = login_customer(&app, &other_rif).await;
    let other_token = other_session["accessToken"].as_str().unwrap().to_owned();

    app.get(&format!("/api/portal/invoices/{}", fixture.invoice))
        .token(other_token)
        .await
        .assert_forbidden();
}
