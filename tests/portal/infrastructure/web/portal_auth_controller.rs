use laravel::testing::prelude::*;

use crate::infrastructure::web::{login_customer_with_password, portal_fixture};
use crate::support::auth::admin_token;

#[laravel::test]
async fn validates_login_and_handles_invalid_credentials(app: Application) {
    app.post("/api/portal/auth/login")
        .json(json!({ "rif": " ", "password": "x" }))
        .await
        .assert_bad_request();
    app.post("/api/portal/auth/login")
        .json(json!({ "rif": "J-00000000-0", "password": "none" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn logs_in_refreshes_and_logs_out_portal_customer(app: Application) {
    let fixture = portal_fixture(&app, "Auth").await;
    let login = app
        .post("/api/portal/auth/login")
        .json(json!({ "rif": fixture.rif, "password": fixture.rif }))
        .await;
    login
        .assert_ok()
        .assert_json_path("customer.id", fixture.customer.to_string());
    assert!(!login.json()["accessToken"].as_str().unwrap().is_empty());

    let refresh = app
        .post("/api/portal/auth/refresh")
        .json(json!({ "refreshToken": fixture.refresh_token }))
        .await;
    refresh.assert_ok().assert_json_path("tokenType", "Bearer");
    let new_refresh = refresh.json()["refreshToken"].as_str().unwrap().to_owned();
    assert_ne!(new_refresh, fixture.refresh_token);

    app.post("/api/portal/auth/refresh")
        .json(json!({}))
        .await
        .assert_unauthorized();
    app.post("/api/portal/auth/logout")
        .json(json!({}))
        .await
        .assert_bad_request();
    app.post("/api/portal/auth/logout")
        .json(json!({ "refreshToken": new_refresh.clone() }))
        .await
        .assert_no_content();
    app.post("/api/portal/auth/refresh")
        .json(json!({ "refreshToken": new_refresh }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn changes_portal_password_with_ownership_and_role_checks(app: Application) {
    let fixture = portal_fixture(&app, "Pass").await;
    app.patch("/api/portal/auth/change-password")
        .json(json!({ "currentPassword": fixture.rif, "newPassword": "NewPass1!" }))
        .await
        .assert_unauthorized();
    app.patch("/api/portal/auth/change-password")
        .token(admin_token())
        .json(json!({ "currentPassword": fixture.rif, "newPassword": "NewPass1!" }))
        .await
        .assert_forbidden();
    app.patch("/api/portal/auth/change-password")
        .token(fixture.token.clone())
        .json(json!({ "currentPassword": "Wrong1!", "newPassword": "NewPass1!" }))
        .await
        .assert_unauthorized();
    app.patch("/api/portal/auth/change-password")
        .token(fixture.token.clone())
        .json(json!({ "currentPassword": fixture.rif, "newPassword": "weak" }))
        .await
        .assert_bad_request();
    app.patch("/api/portal/auth/change-password")
        .token(fixture.token)
        .json(json!({ "currentPassword": fixture.rif, "newPassword": "NewPass1!" }))
        .await
        .assert_ok()
        .assert_json_path("id", fixture.customer.to_string());

    app.post("/api/portal/auth/login")
        .json(json!({ "rif": fixture.rif, "password": fixture.rif }))
        .await
        .assert_unauthorized();
    let session = login_customer_with_password(&app, &fixture.rif, "NewPass1!").await;
    assert!(!session["accessToken"].as_str().unwrap().is_empty());
}
