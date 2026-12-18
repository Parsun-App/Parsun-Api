use app::features::platform::auth::authorization::domain::services::permission_catalog::all_permissions;
use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_for_permission_catalog(app: Application) {
    app.get("/api/permissions/catalog").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_permission_catalog_for_authenticated_users(app: Application) {
    let expected = all_permissions();
    app.get("/api/permissions/catalog")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(expected.clone())
        .assert_json_count(expected.len());

    app.get("/api/permissions/catalog")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_count(expected.len())
        .assert_json_path("0", expected[0].clone());
}
