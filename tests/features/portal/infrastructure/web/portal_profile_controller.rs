use laravel::testing::prelude::*;

use crate::infrastructure::web::portal_fixture;
use crate::support::auth::admin_token;

#[laravel::test]
async fn profile_requires_portal_customer_token(app: Application) {
    app.get("/api/portal/profile").await.assert_unauthorized();
    app.get("/api/portal/profile")
        .token(admin_token())
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn returns_customer_profile(app: Application) {
    let fixture = portal_fixture(&app, "Profile").await;
    let response = app.get("/api/portal/profile").token(fixture.token).await;
    response
        .assert_ok()
        .assert_json_path("id", fixture.customer.to_string())
        .assert_json_path("rif", fixture.rif.clone())
        .assert_json_path("portalAccess", true);
}
