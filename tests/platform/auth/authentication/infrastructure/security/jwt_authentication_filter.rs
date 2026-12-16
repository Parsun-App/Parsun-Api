use laravel::testing::prelude::*;

use crate::support::auth::admin_token;

#[laravel::test]
async fn guard_rejects_missing_and_invalid_bearer_tokens(app: Application) {
    app.get("/api/auth/profile").await.assert_unauthorized();

    app.get("/api/auth/profile")
        .header("authorization", "Bearer not-a-jwt")
        .await
        .assert_unauthorized();

    app.get("/api/auth/profile")
        .header("authorization", "Basic abc")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn guard_authenticates_valid_bearer_token(app: Application) {
    app.get("/api/auth/profile")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("email", "gabriel@gmail.com");
}
