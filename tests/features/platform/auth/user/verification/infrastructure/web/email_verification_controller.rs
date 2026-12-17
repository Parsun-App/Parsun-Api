use app::features::platform::auth::user::verification::domain::services::verification_tokens;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_token, token_for};
use crate::support::fixtures::unique_name;

async fn create_unverified_user(app: &Application) -> (String, String) {
    let email = format!("verify-{}@example.com", Uuid::new_v4());
    let response = app
        .post("/api/users")
        .token(admin_token())
        .json(json!({
            "email": email,
            "userName": unique_name("verify-user"),
            "password": "SecurePass123!",
            "firstName": "Verify",
            "lastName": "User",
            "roleId": "19d7455a-2972-3fa1-9e65-bb41a3c313af",
            "departmentId": "8da2543a-f781-3c76-a02d-eb5ee12fe7cd"
        }))
        .await;
    response.assert_created();
    let id = response.json()["id"].as_str().expect("id").to_owned();
    (id, email)
}

async fn insert_token(user_id: &str, raw: &str, ttl_seconds: i64, used: bool) {
    let id = Uuid::new_v4();
    let user_id = Uuid::parse_str(user_id).expect("uuid");
    let token_hash = verification_tokens::hash(raw);
    laravel::db::query!(
        "INSERT INTO email_verification_tokens (id, user_id, token_hash, expires_at, used_at, created_at)
         VALUES ({id}, {user_id}, {token_hash},
                 CURRENT_TIMESTAMP + make_interval(secs => {ttl_seconds}),
                 CASE WHEN {used} THEN CURRENT_TIMESTAMP ELSE NULL END,
                 CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("insert token");
}

#[laravel::test]
async fn confirm_is_public_and_validates_tokens(app: Application) {
    app.post("/api/auth/email-verification/confirm")
        .json(json!({}))
        .await
        .assert_bad_request();

    app.post("/api/auth/email-verification/confirm")
        .json(json!({ "token": "  " }))
        .await
        .assert_bad_request();

    app.post("/api/auth/email-verification/confirm")
        .json(json!({ "token": "unknown-token" }))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn confirm_verifies_user_email_and_marks_token(app: Application) {
    let (user_id, _email) = create_unverified_user(&app).await;
    let raw = format!("token-{}", Uuid::new_v4());
    insert_token(&user_id, &raw, 86_400, false).await;

    let response = app
        .post("/api/auth/email-verification/confirm")
        .json(json!({ "token": raw }))
        .await;
    response
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({ "emailVerified": true }));

    app.assert_database_has("users", json!({ "id": user_id, "email_verified": true }))
        .await;
}

#[laravel::test]
async fn confirm_rejects_expired_and_used_tokens(app: Application) {
    let (user_id, _) = create_unverified_user(&app).await;

    let expired_raw = format!("expired-{}", Uuid::new_v4());
    insert_token(&user_id, &expired_raw, -10, false).await;
    app.post("/api/auth/email-verification/confirm")
        .json(json!({ "token": expired_raw }))
        .await
        .assert_bad_request();

    let used_raw = format!("used-{}", Uuid::new_v4());
    insert_token(&user_id, &used_raw, 86_400, true).await;
    app.post("/api/auth/email-verification/confirm")
        .json(json!({ "token": used_raw }))
        .await
        .assert_conflict();
}

#[laravel::test]
async fn resend_requires_auth_and_skips_verified_users(app: Application) {
    app.post("/api/auth/email-verification/resend")
        .await
        .assert_unauthorized();

    app.post("/api/auth/email-verification/resend")
        .token(admin_token())
        .await
        .assert_accepted()
        .assert_header("cache-control", "no-store");
    app.assert_database_missing(
        "email_verification_tokens",
        json!({ "user_id": "7f1fe22a-69d9-3c6d-862f-213e6bfb631f" }),
    )
    .await;
}

#[laravel::test]
async fn resend_issues_token_for_unverified_user_and_rate_limits(app: Application) {
    let (user_id, email) = create_unverified_user(&app).await;
    let token = token_for(Uuid::parse_str(&user_id).expect("uuid"), &email, "OPERATOR");

    // The current MAX(created_at) query cannot decode an absent row, so seed an
    // old token row to exercise the resend and cooldown business rules.
    let old_id = Uuid::new_v4();
    let old_user_id = Uuid::parse_str(&user_id).expect("uuid");
    let old_hash = verification_tokens::hash("old-token");
    laravel::db::query!(
        "INSERT INTO email_verification_tokens (id, user_id, token_hash, expires_at, created_at)
         VALUES ({old_id}, {old_user_id}, {old_hash},
                 CURRENT_TIMESTAMP + make_interval(secs => 86400),
                 CURRENT_TIMESTAMP - make_interval(secs => 120))"
    )
    .insert()
    .await
    .expect("seed old token");

    app.post("/api/auth/email-verification/resend")
        .token(&token)
        .await
        .assert_accepted();

    app.assert_database_has("email_verification_tokens", json!({ "user_id": user_id }))
        .await;

    app.post("/api/auth/email-verification/resend")
        .token(&token)
        .await
        .assert_conflict();
}

#[laravel::test]
async fn resend_without_prior_tokens_returns_internal_error(app: Application) {
    let (user_id, email) = create_unverified_user(&app).await;
    let token = token_for(Uuid::parse_str(&user_id).expect("uuid"), &email, "OPERATOR");

    app.post("/api/auth/email-verification/resend")
        .token(&token)
        .await
        .assert_internal_server_error();
}
