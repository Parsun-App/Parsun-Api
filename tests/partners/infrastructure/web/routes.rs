use laravel::testing::prelude::*;

use crate::support::auth::admin_token;

#[laravel::test]
async fn partner_routes_are_protected_and_registered(app: Application) {
    app.get("/api/customers").await.assert_unauthorized();
    app.get("/api/suppliers").await.assert_unauthorized();

    let id = uuid::Uuid::new_v4();
    app.get("/api/customers").token(admin_token()).await.assert_ok();
    app.get("/api/suppliers").token(admin_token()).await.assert_ok();
    app.get(&format!("/api/customers/{id}/balance"))
        .token(admin_token())
        .await
        .assert_ok();
}
