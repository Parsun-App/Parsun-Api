use app::features::platform::auth::authorization::domain::services::permission_catalog::ALL_PERMISSIONS;
use laravel::testing::prelude::*;

use crate::support::auth::{admin_token, operator_token};

#[laravel::test]
async fn requires_authentication_for_permission_catalog(app: Application) {
    app.get("/api/permissions/catalog").await.assert_unauthorized();
}

#[laravel::test]
async fn returns_permission_catalog_for_authenticated_users(app: Application) {
    app.get("/api/permissions/catalog")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json(ALL_PERMISSIONS)
        .assert_json_count(ALL_PERMISSIONS.len());

    app.get("/api/permissions/catalog")
        .token(operator_token())
        .await
        .assert_ok()
        .assert_json_count(ALL_PERMISSIONS.len())
        .assert_json_path("0", ALL_PERMISSIONS[0]);
}
